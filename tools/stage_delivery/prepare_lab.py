#!/usr/bin/env python3
"""Prepare private case configurations; never call the LLM or simulator."""
import argparse
import hashlib
import json
import shlex
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / 'tools/paper_repro'))
import v02


def read(path):
    return json.loads(Path(path).read_text(encoding='utf-8'))


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def existing(config, name):
    value = config.get(name)
    if not isinstance(value, str) or not value or not Path(value).is_absolute():
        raise ValueError(f'{name}: fill in an absolute path')
    path = Path(value).resolve(strict=True)
    if not path.is_file():
        raise ValueError(f'{name}: must be a file')
    return path


def write(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')


def prepare(config_path, selected):
    config = read(config_path)
    llm = existing(config, 'llm_config')
    llm_data = read(llm)
    if llm_data.get('api_key'):
        raise ValueError('Use api_key_env or api_key_file in the private LLM config')
    if not isinstance(llm_data.get('endpoint'), str) or not llm_data['endpoint'].startswith('https://') or not llm_data.get('model'):
        raise ValueError('LLM config needs an HTTPS endpoint and model')
    if not (llm_data.get('api_key_env') or llm_data.get('api_key_file')):
        raise ValueError('LLM config needs api_key_env or api_key_file')
    value = config.get('output_dir')
    if not isinstance(value, str) or not value or not Path(value).is_absolute():
        raise ValueError('output_dir: fill in a new absolute private directory')
    output = Path(value).resolve()
    if output == REPO or REPO in output.parents:
        raise ValueError('output_dir must be outside the repository')
    if output.exists():
        raise ValueError('output_dir must not already exist; use a new run directory')
    cases_root = REPO / 'tools/paper_repro/examples/cases'
    configs = {}
    inputs = {'llm_config': {'sha256': digest(llm)}}
    for name in selected:
        directory = cases_root / name
        source = directory / ('case.vm.example.json' if name == 'tc2_stage' else 'case.json')
        case = read(source)
        for field in ('evidence_package', 'base_spec', 'measurement_definition', 'baseline', 'lab_config'):
            case[field] = str((directory / case[field]).resolve())
        case['template_builder']['path'] = str((directory / case['template_builder']['path']).resolve())
        case.pop('review_only', None)
        case.pop('review_missing', None)
        case['budgets'] = {'max_diagnosis_rounds': 0, 'max_repair_attempts': 0,
                           'max_total_simulations': 1, 'max_llm_calls': 1}
        case.pop('diagnosis', None)
        lab_key = {'tc2_stage': 'tc2_lab_config', 'miller_4_3_2': 'miller_lab_config',
                   'diode_load_cs_4_3_1': 'cs_lab_config'}[name]
        lab = existing(config, lab_key)
        case['lab_config'] = str(lab)
        inputs[lab_key] = {'sha256': digest(lab)}
        lab_data = read(lab)
        if name == 'tc2_stage':
            baseline = existing(config, 'tc2_baseline')
            case['baseline'] = str(baseline)
            if not Path(lab_data['template_root']).is_dir():
                raise ValueError('TC2 template_root does not exist')
        elif name == 'miller_4_3_2':
            case['template_builder']['template_root'] = lab_data['template_root']
            netlist = Path(lab_data['template_root']) / lab_data['netlist_filename']
            if digest(netlist) != lab_data['netlist_sha256']:
                raise ValueError('Miller netlist hash mismatch')
        else:
            docs = REPO / 'docs/reproduction/diode-load-cs-20261126'
            case['base_spec'] = str(docs / 'fixed_point_spec.example.json')
            case['baseline'] = str(docs / 'manual_baseline.example.json')
            case['template_builder']['path'] = str(directory / 'build_diode_cs_template.py')
            netlist = Path(lab_data['netlist_path'])
            if digest(netlist) != lab_data['netlist_sha256']:
                raise ValueError('CS netlist hash mismatch; do not silently replace the reviewed hash')
            if not lab_data.get('slurm_node'):
                raise ValueError('CS slurm_node is missing')
        configs[name] = case
    # Validate all generated configurations before creating the delivery directory.
    import tempfile
    with tempfile.TemporaryDirectory() as temporary:
        for name, case in configs.items():
            path = Path(temporary) / f'{name}.json'
            write(path, case)
            v02.load_case_config(path)
    output.mkdir(parents=True, exist_ok=False)
    lines = ['# 实验室运行命令', '', '在仓库根目录执行。每个案例先启动，再人工审核，最后继续运行。',
             'start 返回 2 且产生确认模板是预期暂停；其他错误先处理，禁止自动确认。', '']
    version = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=REPO, text=True).strip()
    for name, case in configs.items():
        path = output / f'{name}.json'
        if name == 'diode_load_cs_4_3_1':
            measurement = output / 'cs_measurement.json'
            write(measurement, read(case['base_spec'])['measurement'])
            case['measurement_definition'] = str(measurement)
        write(path, case)
        task = output / 'tasks' / name
        quote = shlex.quote
        cli = quote(str(REPO / 'tools/paper_repro/paper_repro.py'))
        lines.extend([f'## {name}', '', '```bash',
            f'python3 {cli} start --case-config {quote(str(path))} --task-dir {quote(str(task))} --llm-provider openai --llm-config {quote(str(llm))}',
            '```', '', '审核 candidate_spec.json，以 confirmation.template.json 为基础另存 confirmation.json；保留候选哈希。',
            '填写审核人、时间、来源、字段与组决定。仅接受有证据支持的值；缺失字段由人工核对后 set，禁止盲目 accept。',
            'regression_mode 保留设计适用性 needs_review。', '', '```bash',
            f'python3 {cli} continue --task-dir {quote(str(task))} --confirmation {quote(str(task / "review/confirmation.json"))} --run-timeout-s 3600',
            f'python3 {cli} status --task-dir {quote(str(task))}', '```', '',
            '检查 task_record.json、run/run_result.json、output/comparison.json、report/final_report.md。', ''])
        inputs[name] = {field: {'sha256': digest(case[field])} for field in
                        ('evidence_package', 'base_spec', 'measurement_definition', 'baseline', 'lab_config')}
        inputs[name]['builder'] = {'sha256': digest(case['template_builder']['path'])}
        inputs[name]['case_config'] = {'sha256': digest(path)}
    write(output / 'input_manifest.json', {'code_commit': version, 'inputs': inputs,
                                         'execution_status': 'NOT_RUN', 'llm_provider': 'openai'})
    (output / 'RUNBOOK.md').write_text('\n'.join(lines) + '\n', encoding='utf-8')
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--config', required=True, type=Path)
    parser.add_argument('--cases', nargs='+', choices=['tc2_stage', 'miller_4_3_2', 'diode_load_cs_4_3_1'],
                        default=['tc2_stage', 'miller_4_3_2', 'diode_load_cs_4_3_1'])
    args = parser.parse_args()
    try:
        output = prepare(args.config, args.cases)
    except (ValueError, KeyError, OSError, v02.CaseConfigError) as exc:
        parser.exit(2, f'Preparation stopped: {exc}\n')
    print(f'Prepared only; no API or Spectre calls. Read {output / "RUNBOOK.md"}')


if __name__ == '__main__':
    main()
