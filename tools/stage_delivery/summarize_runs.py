#!/usr/bin/env python3
"""Summarize task artifacts, retaining failures, missing evidence and archive labels."""
import argparse
import csv
import json
import math
from pathlib import Path

EXPECTED = {
    'tc2_stage': {'gain_db', 'bw_hz', 'ugf_hz', 'pm_deg', 'noise'},
    'miller_4_3_2': {'gain_db', 'bw_hz', 'ugf_hz', 'pm_deg', 'noise'},
    'diode_load_cs_4_3_1': {'gain_db'},
}


def load(path, issues, required=True):
    if not path.is_file():
        if required:
            issues.append('missing:' + path.name)
        return None
    try:
        return json.loads(path.read_text(encoding='utf-8'))
    except (ValueError, OSError):
        issues.append('invalid:' + path.name)
        return None


def summarize(entry, expected_commit, base):
    issues = []
    case = entry['case_id']
    path = Path(entry['path'])
    path = path.resolve() if path.is_absolute() else (base / path).resolve()
    scope = entry.get('scope', 'new_run')
    if scope not in ('new_run', 'archived') or case not in EXPECTED:
        raise ValueError('Unknown case_id or scope')
    record = load(path / 'task_record.json', issues)
    comparison = load(path / 'output/comparison.json', issues, required=False)
    if comparison is None:
        comparison = load(path / 'comparison.json', issues, required=False)
    result = load(path / 'run/run_result.json', issues, required=False)
    if result is None:
        result = load(path / 'run_result.json', issues, required=False)
    calls = None
    ledger = path / 'calls.jsonl'
    if ledger.is_file():
        try:
            calls = [json.loads(line) for line in ledger.read_text().splitlines() if line.strip()]
        except (ValueError, OSError):
            issues.append('invalid:calls.jsonl')
    elif (path / 'calls.json').is_file():
        calls = load(path / 'calls.json', issues)
    if calls is None:
        issues.append('missing:call_ledger')
    if calls is not None and (not isinstance(calls, list) or any(not isinstance(c, dict) for c in calls)):
        issues.append('invalid:call_ledger')
        calls = None
    record = record if isinstance(record, dict) else {}
    comparison = comparison if isinstance(comparison, dict) else {}
    result = result if isinstance(result, dict) else {}
    status = record.get('status', record.get('overall_status', 'NOT_RUN'))
    if status == 'completed':
        if not result:
            issues.append('missing:run_result.json')
        if not comparison:
            issues.append('missing:comparison.json')
    metrics = comparison.get('metrics', [])
    valid_metrics = (isinstance(metrics, list) and all(isinstance(m, dict) for m in metrics))
    names = [m.get('metric') for m in metrics] if valid_metrics else []
    comparison_pass = (comparison.get('overall_pass') is True and valid_metrics
                       and len(names) == len(EXPECTED[case]) and set(names) == EXPECTED[case]
                       and all(m.get('status') == 'PASS' and isinstance(m.get('candidate'), (int, float))
                               and not isinstance(m['candidate'], bool) and math.isfinite(m['candidate']) for m in metrics))
    if status == 'completed' and not comparison_pass:
        issues.append('comparison_incomplete_or_failed')
    stages = record.get('stages', {})
    simulation_stage = stages.get('simulation', {}) if isinstance(stages, dict) else {}
    simulation_pass = (simulation_stage.get('status') == 'success'
                       and simulation_stage.get('return_code') == 0
                       and result.get('runner_return_code') == 0
                       and result.get('status') == 'ok')
    if status == 'completed' and not simulation_pass:
        issues.append('simulation_evidence_incomplete_or_failed')
    calls = calls or []
    llm = [c for c in calls if c.get('kind') == 'llm']
    sim = [c for c in calls if c.get('kind') == 'simulation']
    if any(c.get('return_code') is None for c in calls):
        issues.append('call_return_code_missing')
    failed_calls = sum(c.get('success') is not True or c.get('return_code') != 0 for c in calls)
    real_extraction = any(c.get('phase') == 'extraction' and c.get('provider') in ('openai_compatible', 'codex')
                          and c.get('fixture_used') is False and c.get('success') is True
                          and c.get('return_code') == 0 for c in llm)
    spectre_call = any(c.get('provider') == 'spectre' and c.get('success') is True
                       and c.get('return_code') == 0 for c in sim)
    # The generated input manifest records the intended source version; it is not an independent attestation.
    manifest_path = path.parent.parent / 'input_manifest.json'
    manifest = load(manifest_path, issues, required=False) or {}
    source_commit = entry.get('recorded_commit') or manifest.get('code_commit')
    if scope == 'new_run' and (not expected_commit or source_commit != expected_commit):
        issues.append('source_version_unverified_or_mismatched')
    if status == 'completed' and not spectre_call:
        issues.append('missing:successful_spectre_call')
    regression_pass = status == 'completed' and comparison_pass and simulation_pass and spectre_call and not issues
    if scope == 'archived':
        verdict = 'ARCHIVED_PASS' if regression_pass else 'ARCHIVED_UNVERIFIED'
    elif status in ('failed', 'stopped') or (comparison and comparison.get('overall_pass') is False):
        verdict = 'FAIL'
    elif regression_pass:
        verdict = 'PASS'
    elif status == 'needs_review':
        verdict = 'NEEDS_REVIEW'
    else:
        verdict = 'UNVERIFIED'
    return {'case_id': case, 'path': str(path), 'scope': scope, 'recorded_commit': source_commit,
            'task_status': status, 'verdict': verdict, 'issues': issues,
            'real_ai_extraction_recorded': real_extraction,
            'llm_calls': len(llm), 'simulation_calls': len(sim), 'failed_calls': failed_calls,
            'fixture_calls': sum(c.get('fixture_used') is True or c.get('provider') == 'fixture' for c in llm),
            'metric_pass_count': sum(m.get('status') == 'PASS' for m in metrics) if valid_metrics else 0,
            'metric_required_count': len(EXPECTED[case]), 'stop_reason': record.get('stop_reason'),
            'metrics': metrics if valid_metrics else []}


def write_reports(manifest, manifest_path, output):
    if output.exists():
        raise ValueError('Output already exists; choose a new summary directory')
    rows = [summarize(entry, manifest.get('expected_commit'), manifest_path.parent) for entry in manifest['tasks']]
    case_counts = {name: sum(row['case_id'] == name and row['scope'] == 'new_run' for row in rows) for name in EXPECTED}
    complete = all(count == 1 for count in case_counts.values())
    current = [row for row in rows if row['scope'] == 'new_run']
    all_regressions = complete and all(row['verdict'] == 'PASS' for row in current)
    report = {'expected_commit': manifest.get('expected_commit'), 'scope': 'artifact review; not independent simulator execution',
              'three_current_regressions_pass': all_regressions,
              'at_least_one_real_ai_pipeline_recorded': any(row['verdict'] == 'PASS' and row['real_ai_extraction_recorded'] for row in current),
              'all_three_real_ai_recorded': all_regressions and all(row['real_ai_extraction_recorded'] for row in current),
              'current_case_counts': case_counts, 'tasks': rows}
    output.mkdir(parents=True)
    (output / 'summary.json').write_text(json.dumps(report, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    fields = ['case_id', 'scope', 'verdict', 'task_status', 'real_ai_extraction_recorded', 'llm_calls', 'simulation_calls', 'failed_calls', 'fixture_calls', 'metric_pass_count', 'metric_required_count']
    with (output / 'summary.csv').open('w', encoding='utf-8-sig', newline='') as stream:
        writer = csv.DictWriter(stream, fieldnames=fields)
        writer.writeheader()
        writer.writerows({key: row[key] for key in fields} for row in rows)
    lines = ['# 实验运行汇总', '', '该表核对提交记录，不替代独立执行。ARCHIVED 为历史归档，不计入本轮通过。', '',
             '| 案例 | 范围 | 结论 | AI提取记录 | LLM/仿真调用 | 失败调用 | 指标通过 |', '|---|---|---|---|---|---|---|']
    for row in rows:
        lines.append(f"| {row['case_id']} | {row['scope']} | {row['verdict']} | {row['real_ai_extraction_recorded']} | {row['llm_calls']}/{row['simulation_calls']} | {row['failed_calls']} | {row['metric_pass_count']}/{row['metric_required_count']} |")
    lines.extend(['', f'本轮三个案例回归全部通过：{all_regressions}。', '', '## 需处理项', ''])
    for row in rows:
        if row['issues']:
            lines.append(row['case_id'] + ': ' + ', '.join(row['issues']))
    (output / 'summary.md').write_text('\n'.join(lines) + '\n', encoding='utf-8')
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--manifest', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    try:
        manifest = json.loads(args.manifest.read_text())
        report = write_reports(manifest, args.manifest.resolve(), args.output.resolve())
    except (ValueError, KeyError, OSError, TypeError) as exc:
        parser.exit(2, f'Summary stopped: {exc}\n')
    print(json.dumps({'three_current_regressions_pass': report['three_current_regressions_pass'], 'output': str(args.output)}))
    return 0 if report['three_current_regressions_pass'] else 2


if __name__ == '__main__':
    raise SystemExit(main())
