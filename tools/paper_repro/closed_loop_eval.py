#!/usr/bin/env python3
"""Prepare, run, verify, and report the controlled closed-loop experiment.

This module does not add a new workflow framework. It generates six case
configurations and drives the existing start/continue commands. The comparison
is intentionally limited to the TC2_stage case.
"""

import argparse
import hashlib
import io
import json
import re
import sys
from contextlib import redirect_stdout
from datetime import datetime, timezone
from pathlib import Path
from types import SimpleNamespace

HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path:
    sys.path.insert(0, str(HERE))
import experiment_support
import export_sanitized_evidence as sanitizer
import v02


SCENARIOS = ("normal", "cc_error", "model_path_error")
MODES = ("fail_closed", "repair_enabled")
SCENARIO_LABELS = {
    "normal": "正常配置",
    "cc_error": "Cc 单位错误",
    "model_path_error": "模型引用路径错误",
}
MODE_LABELS = {
    "fail_closed": "无修正",
    "repair_enabled": "闭环",
}


def utc_now():
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def sha256_file(path):
    digest = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def load_json(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def write_json(path, value):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        json.dumps(value, ensure_ascii=False, indent=2, allow_nan=False) + "\n",
        encoding="utf-8",
    )


def default_paths(repo_root):
    repo_root = Path(repo_root).resolve()
    examples = repo_root / "tools" / "paper_repro" / "examples"
    return {
        "builder": repo_root / "tools" / "paper_repro" / "build_tc2_template.py",
        "evidence": examples / "tc2_stage.evidence.json",
        "base_spec": examples / "tc2_stage.base_spec.json",
        "measurement": examples / "cases" / "tc2_stage" / "measurement.json",
    }


def case_config(manifest, scenario, mode):
    if scenario not in SCENARIOS or mode not in MODES:
        raise ValueError("unsupported scenario or mode")
    pair_id = "%s__%s" % (scenario, mode)
    diagnosis = {
        "mode": mode,
        "provider": "openai" if manifest["llm_provider"] == "openai" else "fixture",
        "allowed_fields": [],
        "real_llm_required": manifest["llm_provider"] == "openai",
    }
    if manifest["llm_provider"] == "openai":
        diagnosis["llm_config"] = manifest["llm_config"]
        diagnosis["timeout_s"] = manifest["llm_timeout_s"]
    elif manifest.get("llm_fixture"):
        diagnosis["response_file"] = manifest["llm_fixture"]
    if scenario == "cc_error":
        diagnosis["allowed_fields"] = ["bias.Cc"]
        diagnosis["fault_injection"] = {
            "kind": "parameter_value",
            "field": "bias.Cc",
            "file": "parameters.json",
            "parameter": "Cc",
            "value": "1.2",
        }
    elif scenario == "model_path_error":
        diagnosis["fault_injection"] = {
            "kind": "model_reference_path",
            "file": "netlist/input.scs",
            "invalid_path": "/invalid/lab_model_path/ms011_ms013s_io33_v1p24_spe.lib",
        }
    return {
        "schema_version": "1.0",
        "case_id": "tc2_closed_loop_%s" % pair_id,
        "display_name": "%s - %s" % (SCENARIO_LABELS[scenario], MODE_LABELS[mode]),
        "workflow_mode": "regression",
        "evidence_package": manifest["evidence"],
        "base_spec": manifest["base_spec"],
        "measurement_definition": manifest["measurement"],
        "lab_config": manifest["lab_config"],
        "baseline": manifest["baseline"],
        "template_builder": {"path": manifest["builder"]},
        "budgets": {
            "max_diagnosis_rounds": 1,
            "max_repair_attempts": 1,
            "max_total_simulations": 1,
            "max_llm_calls": 3,
        },
        "diagnosis": diagnosis,
        "experiment": {
            "pair_id": pair_id,
            "scenario": scenario,
            "mode": mode,
            "case_scope": "TC2_stage only",
        },
    }


def command_prepare(args):
    runs_dir = Path(args.runs_dir).resolve()
    if runs_dir.exists() and any(runs_dir.iterdir()):
        raise SystemExit("runs dir must be absent or empty: %s" % runs_dir)
    runs_dir.mkdir(parents=True, exist_ok=True)
    paths = default_paths(args.repo_root)
    manifest = {
        "schema_version": "1.0",
        "experiment_id": "closed-loop-eval-20261126",
        "created_at": utc_now(),
        "repo_root": str(Path(args.repo_root).resolve()),
        "runs_dir": str(runs_dir),
        "lab_config": str(Path(args.lab_config).resolve()),
        "llm_provider": args.llm_provider,
        "llm_config": str(Path(args.llm_config).resolve()) if args.llm_config else None,
        "llm_fixture": str(Path(args.llm_fixture).resolve()) if args.llm_fixture else None,
        "evidence": str(Path(args.evidence or paths["evidence"]).resolve()),
        "base_spec": str(Path(args.base_spec or paths["base_spec"]).resolve()),
        "measurement": str(Path(args.measurement or paths["measurement"]).resolve()),
        "baseline": str(Path(args.baseline).resolve()),
        "builder": str(Path(args.builder or paths["builder"]).resolve()),
        "llm_timeout_s": args.llm_timeout_s,
        "run_timeout_s": args.run_timeout_s,
        "human_interventions": 0,
        "setup_confirmations_per_task": 1,
        "tasks": [],
    }
    for scenario in SCENARIOS:
        for mode in MODES:
            config = case_config(manifest, scenario, mode)
            config_path = runs_dir / "configs" / ("%s.json" % config["experiment"]["pair_id"])
            config_path.parent.mkdir(parents=True, exist_ok=True)
            write_json(config_path, config)
            manifest["tasks"].append({
                "pair_id": config["experiment"]["pair_id"],
                "scenario": scenario,
                "mode": mode,
                "case_config": str(config_path),
                "task_dir": str(runs_dir / "tasks" / config["experiment"]["pair_id"]),
                "expected_status": "completed" if scenario == "normal" or mode == "repair_enabled" else "needs_review",
                "human_interventions": 0,
                "setup_confirmations": 1,
            })
    manifest["input_hashes"] = {
        key: sha256_file(manifest[key])
        for key in ("evidence", "base_spec", "measurement", "baseline", "builder")
    }
    lab_for_case = {"_resolved": {"lab_config": manifest["lab_config"]}}
    resolved_lab = experiment_support.load_lab_config(lab_for_case)
    manifest["resolved_model_path_ids"] = [
        item["id"] for item in experiment_support.allowed_model_paths(resolved_lab)
    ]
    write_json(runs_dir / "manifest.json", manifest)
    print(json.dumps({
        "status": "prepared",
        "runs_dir": str(runs_dir),
        "task_count": len(manifest["tasks"]),
        "manifest": str(runs_dir / "manifest.json"),
    }, ensure_ascii=False, indent=2))
    return 0


def fill_confirmation(task_dir):
    template_path = Path(task_dir) / "review" / "confirmation.template.json"
    confirmation = load_json(template_path)
    confirmation["confirmer"] = "FJX_EXPERIMENT_SETUP"
    confirmation["confirmed_at"] = utc_now()
    confirmation["source"] = "Frozen TC2_stage setup; values not changed by setup"
    for item in confirmation.get("fields", {}).values():
        item["source"] = confirmation["source"]
    for item in confirmation.get("groups", {}).values():
        item["source"] = confirmation["source"]
    output = Path(task_dir) / "review" / "confirmation.json"
    write_json(output, confirmation)
    return output


def run_one(manifest, task_entry):
    task_dir = Path(task_entry["task_dir"])
    if task_dir.exists():
        return {"pair_id": task_entry["pair_id"], "status": "exists", "return_code": None}
    start = SimpleNamespace(
        case_config=task_entry["case_config"],
        runs_dir=manifest["runs_dir"],
        task_dir=str(task_dir),
        confirmation=None,
        llm_provider=manifest["llm_provider"],
        llm_fixture=manifest.get("llm_fixture"),
        llm_config=manifest.get("llm_config"),
        llm_timeout_s=manifest["llm_timeout_s"],
        run_timeout_s=manifest["run_timeout_s"],
    )
    started = utc_now()
    output = io.StringIO()
    return_code = None
    error = None
    try:
        with redirect_stdout(output):
            return_code = v02.start_case(start)
            if return_code == 2:
                confirmation = fill_confirmation(task_dir)
                return_code = v02.continue_case(SimpleNamespace(
                    task_dir=str(task_dir),
                    confirmation=str(confirmation),
                    run_timeout_s=manifest["run_timeout_s"],
                ))
    except Exception as exc:
        error = str(exc)
    finished = utc_now()
    task_dir.mkdir(parents=True, exist_ok=True)
    (task_dir / "console.log").write_text(output.getvalue(), encoding="utf-8")
    expected_codes = (0,) if task_entry["scenario"] == "normal" or task_entry["mode"] == "repair_enabled" else (2,)
    if error is None and return_code not in expected_codes:
        error = "unexpected return code: %r" % (return_code,)
    result = {
        "pair_id": task_entry["pair_id"],
        "scenario": task_entry["scenario"],
        "mode": task_entry["mode"],
        "status": "finished" if error is None else "error",
        "return_code": return_code,
        "error": error,
        "started_at": started,
        "finished_at": finished,
        "task_dir": str(task_dir),
    }
    write_json(task_dir / "experiment_run.json", result)
    return result


def command_run(args):
    runs_dir = Path(args.runs_dir).resolve()
    manifest = load_json(runs_dir / "manifest.json")
    selected = set(args.only or [])
    results = []
    for task_entry in manifest["tasks"]:
        if selected and task_entry["pair_id"] not in selected:
            continue
        result = run_one(manifest, task_entry)
        results.append(result)
        write_json(runs_dir / "experiment_results.json", results)
        if result.get("status") == "error" and not args.continue_on_error:
            break
    print(json.dumps({
        "status": "finished",
        "results": results,
    }, ensure_ascii=False, indent=2))
    return 0 if all(item.get("status") in ("finished", "exists") for item in results) else 3


def parse_duration(record):
    try:
        start = datetime.fromisoformat(record["created_at"])
        end = datetime.fromisoformat(record["updated_at"])
        return max(0.0, (end - start).total_seconds())
    except Exception:
        return None


def comparison_summary(comparison):
    if not comparison:
        return "N/A (未进入仿真)"
    metrics = comparison.get("metrics", [])
    passed = sum(1 for item in metrics if item.get("status") == "PASS")
    rel_errors = [abs(item.get("rel_error") or 0.0) for item in metrics]
    max_rel = max(rel_errors) if rel_errors else 0.0
    overall = "PASS" if comparison.get("overall_pass") else "FAIL"
    return "%s %s %d/%d; max_rel=%.4f%%" % (
        overall,
        "指标",
        passed,
        len(metrics),
        max_rel * 100.0,
    )


def task_summary(task_entry):
    task_dir = Path(task_entry["task_dir"])
    record_path = task_dir / "task_record.json"
    record = load_json(record_path) if record_path.is_file() else {}
    comparison_path = task_dir / "output" / "comparison.json"
    comparison = load_json(comparison_path) if comparison_path.is_file() else None
    calls = experiment_support.summarize_calls(task_dir)
    stop_reason = record.get("stop_reason")
    return {
        "pair_id": task_entry["pair_id"],
        "scenario": task_entry["scenario"],
        "mode": task_entry["mode"],
        "task_dir": str(task_dir),
        "status": record.get("status") or record.get("overall_status") or "not_run",
        "completed": record.get("status") == "completed",
        "final_metric_error": comparison_summary(comparison),
        "llm_calls": calls["llm"]["total"],
        "llm_success": calls["llm"]["success"],
        "llm_failure": calls["llm"]["failure"],
        "llm_fixture": calls["llm"]["fixture"],
        "simulation_calls": calls["simulation"]["total"],
        "simulation_success": calls["simulation"]["success"],
        "simulation_failure": calls["simulation"]["failure"],
        "human_interventions": task_entry.get("human_interventions", 0),
        "setup_confirmations": task_entry.get("setup_confirmations", 0),
        "duration_s": parse_duration(record),
        "stop_reason": stop_reason,
        "diagnosis": record.get("diagnosis", {}),
        "calls": experiment_support.read_calls(task_dir),
        "comparison": comparison,
    }


def build_checks(summaries, manifest):
    by_id = {item["pair_id"]: item for item in summaries}
    checks = {}
    checks["six_tasks_present"] = all(
        item["status"] != "not_run" for item in summaries
    )
    checks["same_input_hashes"] = all(
        item["status"] == "not_run"
        or load_json(Path(item["task_dir"]) / "task_record.json").get("inputs")
        == load_json(Path(manifest["tasks"][0]["task_dir"]) / "task_record.json").get("inputs")
        for item in summaries
    )
    checks["all_real_llm"] = all(item["llm_fixture"] == 0 for item in summaries)
    checks["normal_pair_completed"] = all(
        by_id["normal__%s" % mode]["completed"] for mode in MODES
    )
    checks["faulty_fail_closed_stopped"] = all(
        by_id["%s__fail_closed" % scenario]["status"] == "needs_review"
        and by_id["%s__fail_closed" % scenario]["simulation_calls"] == 0
        for scenario in ("cc_error", "model_path_error")
    )
    checks["faulty_repair_completed"] = all(
        by_id["%s__repair_enabled" % scenario]["completed"]
        and bool(by_id["%s__repair_enabled" % scenario]["comparison"])
        and by_id["%s__repair_enabled" % scenario]["comparison"].get("overall_pass") is True
        for scenario in ("cc_error", "model_path_error")
    )
    checks["all_call_return_codes_present"] = all(
        call.get("return_code") is not None
        for item in summaries for call in item["calls"]
    )
    checks["no_human_intervention"] = all(
        item["human_interventions"] == 0 for item in summaries
    )
    return checks


def sanitize_prompt(text):
    text = re.sub(r"(?<![A-Za-z0-9_])/(?:home|project|opt|tmp|var|data)/[^\s\"']+", "<REDACTED_PATH>", text)
    return text


def export_task(task_entry, destination):
    task_dir = Path(task_entry["task_dir"])
    destination = Path(destination)
    record_path = task_dir / "task_record.json"
    if not record_path.is_file():
        return
    record = load_json(record_path)
    write_json(destination / "task_record.json", sanitizer.sanitize_json(record))
    calls = experiment_support.read_calls(task_dir)
    write_json(destination / "calls.json", sanitizer.sanitize_json(calls))
    for rel in ("run/run_result.json", "output/comparison.json"):
        source = task_dir / rel
        if source.is_file():
            write_json(destination / rel, sanitizer.sanitize_json(load_json(source)))
    diagnosis = task_dir / "diagnosis"
    if diagnosis.is_dir():
        prompt = diagnosis / "prompt.txt"
        if prompt.is_file():
            (destination / "diagnosis").mkdir(parents=True, exist_ok=True)
            (destination / "diagnosis" / "prompt.txt").write_text(
                sanitize_prompt(prompt.read_text(encoding="utf-8")), encoding="utf-8"
            )
        for name in ("error.json", "action.json", "validation_result.json"):
            source = diagnosis / name
            if source.is_file():
                write_json(destination / "diagnosis" / name, sanitizer.sanitize_json(load_json(source)))
        response = diagnosis / "response.json"
        if response.is_file():
            try:
                value = json.loads(response.read_text(encoding="utf-8"))
            except Exception:
                value = response.read_text(encoding="utf-8")
            write_json(destination / "diagnosis" / "response.json", sanitizer.sanitize_json(value))
        if record.get("diagnosis", {}).get("diff") is not None:
            write_json(
                destination / "diagnosis" / "diff.json",
                sanitizer.sanitize_json(record["diagnosis"]["diff"]),
            )


def export_all(runs_dir, export_dir, summaries, checks):
    export_dir = Path(export_dir).resolve()
    if export_dir.exists():
        raise SystemExit("export dir already exists: %s" % export_dir)
    export_dir.mkdir(parents=True)
    for item in summaries:
        export_task(item, export_dir / "tasks" / item["pair_id"])
    write_json(export_dir / "results.json", sanitizer.sanitize_json(summaries))
    write_json(export_dir / "checks.json", checks)
    readme = """# Closed-loop repair case-level evidence\n\nSix paired TC2_stage tasks are included. Stopped tasks intentionally have no\nsimulation result. No netlist, PSF, model library, API key, SSH key or full\nSpectre log is included. Absolute private paths are redacted.\n"""
    (export_dir / "README.md").write_text(readme, encoding="utf-8")
    lines = []
    for path in sorted(export_dir.rglob("*")):
        if path.is_file() and path.name != "SHA256SUMS.txt":
            lines.append("%s  %s" % (sha256_file(path), path.relative_to(export_dir).as_posix()))
    (export_dir / "SHA256SUMS.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")


def command_report(args):
    runs_dir = Path(args.runs_dir).resolve()
    manifest = load_json(runs_dir / "manifest.json")
    summaries = [task_summary(item) for item in manifest["tasks"]]
    checks = build_checks(summaries, manifest)
    write_json(runs_dir / "results.json", summaries)
    write_json(runs_dir / "checks.json", checks)
    lines = [
        "# 闭环修正与单次执行对照实验结果",
        "",
        "样本范围：仅 TC2_stage，案例级结论，不宣称统计显著性。",
        "",
        "| 场景 | 模式 | 是否完成 | 最终指标误差 | LLM调用数 | 仿真调用数 | 人工干预数 | 耗时(s) | 停止原因 |",
        "|---|---|---:|---|---:|---:|---:|---:|---|",
    ]
    for item in summaries:
        lines.append(
            "| %s | %s | %s | %s | %d (%d成功/%d失败) | %d | %d (setup=%d) | %s | %s |" % (
                SCENARIO_LABELS[item["scenario"]],
                MODE_LABELS[item["mode"]],
                "是" if item["completed"] else "否",
                item["final_metric_error"],
                item["llm_calls"],
                item["llm_success"],
                item["llm_failure"],
                item["simulation_calls"],
                item["human_interventions"],
                item["setup_confirmations"],
                "%.1f" % item["duration_s"] if item["duration_s"] is not None else "N/A",
                item["stop_reason"] or "",
            )
        )
    lines.extend([
        "",
        "## 校验清单",
        "",
    ])
    for name, passed in checks.items():
        lines.append("- [%s] `%s`" % ("x" if passed else " ", name))
    report_path = runs_dir / "RESULTS.md"
    report_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    if args.export_dir:
        export_all(runs_dir, args.export_dir, summaries, checks)
    print(json.dumps({
        "status": "reported",
        "report": str(report_path),
        "checks": checks,
        "all_checks_pass": all(checks.values()),
    }, ensure_ascii=False, indent=2))
    return 0 if all(checks.values()) else 4


def command_verify(args):
    runs_dir = Path(args.runs_dir).resolve()
    manifest = load_json(runs_dir / "manifest.json")
    summaries = [task_summary(item) for item in manifest["tasks"]]
    checks = build_checks(summaries, manifest)
    write_json(runs_dir / "checks.json", checks)
    print(json.dumps(checks, ensure_ascii=False, indent=2))
    return 0 if all(checks.values()) else 4


def main(argv=None):
    parser = argparse.ArgumentParser(description="TC2 closed-loop repair comparison")
    sub = parser.add_subparsers(dest="command", required=True)

    prepare = sub.add_parser("prepare")
    prepare.add_argument("--repo-root", default=str(HERE.parents[1]))
    prepare.add_argument("--runs-dir", required=True)
    prepare.add_argument("--lab-config", required=True)
    prepare.add_argument("--baseline", required=True)
    prepare.add_argument("--builder")
    prepare.add_argument("--evidence")
    prepare.add_argument("--base-spec")
    prepare.add_argument("--measurement")
    prepare.add_argument("--llm-provider", choices=("openai", "fixture"), default="openai")
    prepare.add_argument("--llm-config")
    prepare.add_argument("--llm-fixture")
    prepare.add_argument("--llm-timeout-s", type=float, default=600)
    prepare.add_argument("--run-timeout-s", type=int, default=3600)
    prepare.set_defaults(func=command_prepare)

    run = sub.add_parser("run")
    run.add_argument("--runs-dir", required=True)
    run.add_argument("--only", action="append")
    run.add_argument("--continue-on-error", action="store_true")
    run.set_defaults(func=command_run)

    report = sub.add_parser("report")
    report.add_argument("--runs-dir", required=True)
    report.add_argument("--export-dir")
    report.set_defaults(func=command_report)

    verify = sub.add_parser("verify")
    verify.add_argument("--runs-dir", required=True)
    verify.set_defaults(func=command_verify)

    args = parser.parse_args(argv)
    if args.command == "prepare" and args.llm_provider == "openai" and not args.llm_config:
        parser.error("--llm-config is required for openai")
    if args.command == "prepare" and args.llm_provider == "fixture" and not args.llm_fixture:
        parser.error("--llm-fixture is required for fixture")
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())
