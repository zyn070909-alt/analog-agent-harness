"""Harness v0.2 case configuration and unified command support."""

import copy
import json
import shutil
import sys
from datetime import datetime, timezone
from pathlib import Path
from types import SimpleNamespace

import paper_repro as core


class CaseConfigError(core.PipelineError):
    pass


def _resolve_path(base_dir, value):
    path = Path(value)
    if not path.is_absolute():
        path = Path(base_dir) / path
    return path.resolve()


def load_case_config(path):
    path = Path(path).resolve()
    if not path.is_file():
        raise CaseConfigError("case config not found: %s" % path, 2)
    data = core.load_json(path)
    required = (
        "schema_version",
        "case_id",
        "evidence_package",
        "base_spec",
        "measurement_definition",
        "lab_config",
        "baseline",
        "template_builder",
        "budgets",
    )
    missing = [key for key in required if key not in data]
    if missing:
        raise CaseConfigError("case config missing fields: %s" % missing, 2)
    if not isinstance(data.get("case_id"), str) or not data["case_id"].strip():
        raise CaseConfigError("case_id must be a non-empty string", 2)
    base_dir = path.parent
    resolved = {
        "evidence_package": _resolve_path(base_dir, data["evidence_package"]),
        "base_spec": _resolve_path(base_dir, data["base_spec"]),
        "measurement_definition": _resolve_path(base_dir, data["measurement_definition"]),
        "lab_config": _resolve_path(base_dir, data["lab_config"]),
        "baseline": _resolve_path(base_dir, data["baseline"]),
    }
    builder = data["template_builder"]
    if not isinstance(builder, dict) or not builder.get("path"):
        raise CaseConfigError("template_builder.path is required", 2)
    resolved["template_builder"] = _resolve_path(base_dir, builder["path"])
    if builder.get("template_root"):
        resolved["template_root"] = _resolve_path(base_dir, builder["template_root"])
    diagnosis = data.get("diagnosis", {})
    if diagnosis.get("llm_config"):
        resolved["diagnosis_llm_config"] = _resolve_path(base_dir, diagnosis["llm_config"])
    if diagnosis.get("response_file"):
        resolved["diagnosis_response_file"] = _resolve_path(base_dir, diagnosis["response_file"])
    missing_files = []
    for key in ("evidence_package", "base_spec", "measurement_definition", "lab_config", "baseline", "template_builder"):
        if not resolved[key].is_file():
            missing_files.append("%s=%s" % (key, resolved[key]))
    if resolved.get("template_root") and not resolved["template_root"].is_dir():
        missing_files.append("template_root=%s" % resolved["template_root"])
    if data.get("review_only") is True:
        review_missing = data.get("review_missing")
        if not isinstance(review_missing, list) or not review_missing or any(
            not isinstance(item, str) or not item.strip() for item in review_missing
        ):
            raise CaseConfigError("review_only requires a non-empty review_missing list", 2)
        missing_files = [
            "%s=%s" % (key, resolved[key])
            for key in ("evidence_package", "base_spec", "measurement_definition")
            if not resolved[key].is_file()
        ]
    if missing_files:
        raise CaseConfigError("case files not found: " + "; ".join(missing_files), 2)
    measurement = core.load_json(resolved["measurement_definition"])
    base_spec = core.load_json(resolved["base_spec"])
    budgets = data["budgets"]
    for key in ("max_diagnosis_rounds", "max_repair_attempts", "max_total_simulations"):
        value = budgets.get(key)
        if isinstance(value, bool) or not isinstance(value, int) or value < 0:
            raise CaseConfigError("invalid budget %s: %r" % (key, value), 2)
    if budgets["max_total_simulations"] < 1:
        raise CaseConfigError("max_total_simulations must be >= 1", 2)
    diagnosis = data.get("diagnosis", {})
    if diagnosis.get("fault_injection") and diagnosis.get("real_llm_required") and diagnosis.get("provider", "fixture") == "fixture":
        raise CaseConfigError("diagnosis.real_llm_required forbids fixture provider", 2)
    allowed = diagnosis.get("allowed_fields", [])
    if not isinstance(allowed, list) or any(not isinstance(item, str) for item in allowed):
        raise CaseConfigError("diagnosis.allowed_fields must be a string array", 2)
    result = copy.deepcopy(data)
    result["_path"] = str(path)
    result["_resolved"] = {key: str(value) for key, value in resolved.items()}
    result["_measurement"] = measurement
    result["_base_spec"] = base_spec
    result["_base_spec_sha256"] = core.sha256_file(resolved["base_spec"])
    return result


def attach_case(task_dir, case):
    task_dir = Path(task_dir).resolve()
    state_path = task_dir / "state.json"
    if not state_path.is_file():
        raise CaseConfigError("task state not found: %s" % state_path, 2)
    state = core.load_json(state_path)
    copied = task_dir / "input" / "case_config.json"
    shutil.copy2(case["_path"], copied)
    resolved = case["_resolved"]
    base_spec = case["_base_spec"]
    state["task_record_version"] = "0.2"
    state["case_id"] = case["case_id"]
    state["status"] = state.get("overall_status", "running")
    state["spec_version"] = base_spec.get("schema_version")
    candidate_path = task_dir / "review" / "candidate_spec.json"
    candidate = core.load_json(candidate_path) if candidate_path.is_file() else base_spec
    state["model"] = candidate.get("model", base_spec.get("model", {}))
    state["builder"] = {
        "path": resolved["template_builder"],
        "template_root": resolved.get("template_root"),
        "case_config": str(copied.relative_to(task_dir)),
    }
    state["baseline"] = resolved["baseline"]
    state["measurement_definition"] = resolved["measurement_definition"]
    state["budgets"] = copy.deepcopy(case["budgets"])
    state["budget_usage"] = {
        "diagnosis_rounds": 0,
        "repair_attempts": 0,
        "simulations": 0,
    }
    state["checkpoints"] = []
    state["diagnosis"] = {}
    state["case"] = {
        "case_id": case["case_id"],
        "display_name": case.get("display_name", case["case_id"]),
        "case_config": str(copied.relative_to(task_dir)),
        "case_config_sha256": core.sha256_file(copied),
        "workflow_mode": case.get("workflow_mode", "standard"),
        "spec_version": base_spec.get("schema_version"),
        "model": state["model"],
        "builder": state["builder"],
        "lab_config": resolved["lab_config"],
        "baseline": resolved["baseline"],
        "measurement_definition": resolved["measurement_definition"],
        "budgets": state["budgets"],
        "diagnosis": case.get("diagnosis", {}),
        "_resolved": resolved,
        "_path": case.get("_path"),
    }
    core.save_state(task_dir, state)
    return state


def start_case(args):
    case = load_case_config(args.case_config)
    task_dir = Path(args.task_dir).resolve() if args.task_dir else Path(args.runs_dir).resolve() / core.task_identifier()
    if case.get("review_only") is True:
        task_dir.mkdir(parents=True, exist_ok=False)
        state = {
            "case_id": case["case_id"],
            "status": "needs_review",
            "overall_status": "needs_review",
            "current_stage": "needs_review_or_confirmation",
            "stop_reason": "case_review_only",
            "review_missing": case["review_missing"],
            "budget_usage": {"simulations": 0},
        }
        core.save_state(task_dir, state)
        print(json.dumps({**state, "task_dir": str(task_dir)}, ensure_ascii=False, indent=2))
        return 2
    extract_args = SimpleNamespace(
        evidence=case["_resolved"]["evidence_package"],
        spec_template=case["_resolved"]["base_spec"],
        runs_dir=str(Path(args.runs_dir).resolve()),
        task_dir=str(task_dir),
        llm_provider=args.llm_provider,
        llm_fixture=args.llm_fixture,
        llm_config=args.llm_config,
        llm_timeout_s=args.llm_timeout_s,
    )
    code = core.extract_task(extract_args)
    if code not in (0, 2):
        return code
    state = attach_case(task_dir, case)
    state["current_stage"] = "needs_review_or_confirmation" if code == 2 else "template_build"
    core.save_state(task_dir, state)
    if args.confirmation:
        continue_args = SimpleNamespace(
            task_dir=str(task_dir),
            confirmation=str(Path(args.confirmation).resolve()),
            builder=None,
            lab_config=None,
            baseline=None,
            run_timeout_s=args.run_timeout_s,
        )
        return continue_case(continue_args)
    return code


def load_task_state(task_dir):
    task_dir = Path(task_dir).resolve()
    task_record = task_dir / "task_record.json"
    state_path = task_dir / "state.json"
    if task_record.is_file():
        return core.load_json(task_record)
    if state_path.is_file():
        return core.load_json(state_path)
    raise CaseConfigError("task record not found: %s" % task_dir, 2)


def _run_diagnosis_llm(prompt, task_dir, case):
    diagnosis = case.get("diagnosis", {})
    provider = diagnosis.get("provider", "fixture")
    diagnosis_dir = Path(task_dir) / "diagnosis"
    diagnosis_dir.mkdir(parents=True, exist_ok=True)
    (diagnosis_dir / "prompt.txt").write_text(prompt, encoding="utf-8")
    if provider == "fixture":
        response_file = case.get("_resolved", {}).get("diagnosis_response_file")
        if not response_file or not Path(response_file).is_file():
            raise CaseConfigError("diagnosis response_file is missing", 2)
        raw = Path(response_file).read_text(encoding="utf-8")
    elif provider == "openai":
        config_path = case.get("_resolved", {}).get("diagnosis_llm_config")
        if not config_path or not Path(config_path).is_file():
            raise CaseConfigError("diagnosis llm_config is missing", 2)
        raw = core.openai_content(core.load_json(config_path), prompt, float(diagnosis.get("timeout_s", 300)))
    else:
        raise CaseConfigError("unsupported diagnosis provider: %r" % provider, 2)
    (diagnosis_dir / "response.json").write_text(raw, encoding="utf-8")
    return core.parse_llm_json(raw), {"provider": provider, "raw_output": raw}


def _diagnosis_prompt(case, error):
    return (
        "你是模拟电路复现诊断器。只允许从冻结确认规格恢复已确认字段，或请求人工/停止。\n"
        "不得生成新设计参数，不得修改未授权字段，不得进行参数优化。\n"
        "输出 JSON，字段为 action、field、value、unit、evidence_ids、reason。\n"
        "action 只能是 restore_confirmed_field、request_human、stop。\n"
        "allowed_fields: "
        + json.dumps(case.get("diagnosis", {}).get("allowed_fields", []), ensure_ascii=False)
        + "\n错误信息:\n"
        + json.dumps(error, ensure_ascii=False, indent=2)
    )


def _build_diagnosis_hook(case):
    diagnosis = case.get("diagnosis", {})
    fault = diagnosis.get("fault_injection")
    if not fault:
        return None

    def hook(task_dir, state, confirmed_path, build_info):
        core.set_stage(state, "diagnosis_or_finish", "running")
        workdir = Path(build_info["workdir"])
        confirmed = core.load_json(confirmed_path)
        target_file = workdir / fault.get("file", "parameters.json")
        parameter = fault.get("parameter", "Cc")
        if not target_file.is_file():
            raise CaseConfigError("fault injection target not found: %s" % target_file, 2)
        actual_doc = core.load_json(target_file)
        actual_value = actual_doc.get(parameter)
        expected = core.get_path(confirmed, fault["field"])
        injected = fault.get("value")
        actual_doc[parameter] = injected
        core.write_json(target_file, actual_doc)
        error = {
            "field": fault["field"],
            "parameter": parameter,
            "expected": expected,
            "detected_value": str(actual_value),
            "injected_value": injected,
            "target": str(target_file),
        }
        diagnosis_dir = Path(task_dir) / "diagnosis"
        core.write_json(diagnosis_dir / "error.json", error)
        budgets = case.get("budgets", {})
        usage = state.setdefault("budget_usage", {})
        if usage.get("diagnosis_rounds", 0) >= budgets.get("max_diagnosis_rounds", 0):
            raise CaseConfigError("diagnosis budget exhausted", 2)
        evidence_path = case.get("_resolved", {}).get("evidence_package")
        if not evidence_path or not Path(evidence_path).is_file():
            raise CaseConfigError("diagnosis evidence package is missing", 2)
        evidence_by_id = core.validate_evidence_package(core.load_json(evidence_path))
        action, llm_record = _run_diagnosis_llm(_diagnosis_prompt(case, error), task_dir, case)
        action = apply_diagnosis_action(
            action,
            confirmed,
            diagnosis.get("allowed_fields", []),
            evidence_by_id,
        )
        checkpoint_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
        checkpoint = diagnosis_dir / "checkpoints" / checkpoint_id / "circuit-interface"
        shutil.copytree(workdir, checkpoint)
        if action["action"] == "restore_confirmed_field":
            usage = state.setdefault("budget_usage", {})
            if usage.get("repair_attempts", 0) >= budgets.get("max_repair_attempts", 0):
                raise CaseConfigError("repair budget exhausted", 2)
            core.repro_cli.apply_execution_spec(confirmed, workdir)
            usage["repair_attempts"] = usage.get("repair_attempts", 0) + 1
        elif action["action"] == "request_human":
            state["overall_status"] = "needs_review"
            state["status"] = "needs_review"
            state["stop_reason"] = "diagnosis_requested_human"
            core.save_state(task_dir, state)
            raise CaseConfigError("diagnosis requested human", 2)
        elif action["action"] == "stop":
            state["overall_status"] = "stopped"
            state["status"] = "stopped"
            state["stop_reason"] = "diagnosis_stopped"
            core.save_state(task_dir, state)
            raise CaseConfigError("diagnosis stopped", 2)
        state.setdefault("budget_usage", {})["diagnosis_rounds"] = state.get("budget_usage", {}).get("diagnosis_rounds", 0) + 1
        state.setdefault("checkpoints", []).append({
            "checkpoint_id": checkpoint_id,
            "path": str(checkpoint.relative_to(task_dir)),
            "reason": "before diagnosis repair",
        })
        state["diagnosis"] = {
            "status": "success",
            "action": action,
            "llm": llm_record,
            "error": error,
            "checkpoint_id": checkpoint_id,
            "diff": {
                "before": {parameter: injected},
                "after": {parameter: core.repro_cli.normalize_quantity(action.get("value"), action.get("unit"))[0] if action["action"] == "restore_confirmed_field" else None},
            },
        }
        core.write_json(diagnosis_dir / "action.json", action)
        core.set_stage(state, "diagnosis_or_finish", "success", artifacts=[core.artifact_record(diagnosis_dir / "action.json", task_dir)])
        core.save_state(task_dir, state)
        return action

    return hook


def continue_case(args):
    task_dir = Path(args.task_dir).resolve()
    state = load_task_state(task_dir)
    if state.get("stop_reason") == "case_review_only":
        print(json.dumps({**state, "task_dir": str(task_dir)}, ensure_ascii=False, indent=2))
        return 2
    case = state.get("case")
    if not case:
        raise CaseConfigError("task has no v0.2 case record", 2)
    if not args.confirmation:
        raise CaseConfigError("confirmation file is required", 2)

    budgets = case.get("budgets", {})
    usage = state.setdefault("budget_usage", {})
    if usage.get("simulations", 0) >= budgets.get("max_total_simulations", 0):
        state["overall_status"] = "failed"
        state["status"] = "failed"
        state["stop_reason"] = "simulation_budget_exhausted"
        core.set_stage(state, "simulation", "blocked", error="simulation budget exhausted")
        core.save_state(task_dir, state)
        print(json.dumps({
            "status": "failed",
            "task_dir": str(task_dir),
            "error": "simulation budget exhausted",
            "stop_reason": "simulation_budget_exhausted",
        }, ensure_ascii=False, indent=2))
        return 3

    continue_args = SimpleNamespace(
        task_dir=str(task_dir),
        confirmation=str(Path(args.confirmation).resolve()),
        builder=case["builder"]["path"],
        lab_config=case["lab_config"],
        baseline=case["baseline"],
        run_timeout_s=getattr(args, "run_timeout_s", 3600),
    )
    if not (Path(continue_args.builder).is_file() and Path(continue_args.lab_config).is_file() and Path(continue_args.baseline).is_file()):
        raise CaseConfigError("case builder, lab config or baseline is missing", 2)
    hook = _build_diagnosis_hook(case)
    if hook is None:
        def hook(task_dir, state, confirmed_path, build_info):
            core.set_stage(state, "diagnosis_or_finish", "skipped", error=None)
            core.save_state(task_dir, state)
    code = core.continue_task(continue_args, post_build_hook=hook)
    state = load_task_state(task_dir)
    if state.get("budget_usage") is not None:
        if state.get("stages", {}).get("simulation", {}).get("status") in ("success", "failed"):
            state["budget_usage"]["simulations"] = state.get("budget_usage", {}).get("simulations", 0) + 1
    confirmed_path = task_dir / "review" / "confirmed_spec.json"
    if confirmed_path.is_file():
        state["model"] = core.load_json(confirmed_path).get("model", state.get("model", {}))
    state["status"] = state.get("overall_status")
    if "case" not in state:
        state["case"] = case
    core.save_state(task_dir, state)
    return code


def status_case(args):
    state = load_task_state(args.task_dir)
    stages = state.get("stages", {})
    status = {
        "task_id": state.get("task_id"),
        "case_id": state.get("case_id"),
        "status": state.get("status") or state.get("overall_status"),
        "current_stage": state.get("current_stage"),
        "stop_reason": state.get("stop_reason"),
        "spec_version": state.get("spec_version"),
        "model": state.get("model"),
        "builder": state.get("builder"),
        "baseline": state.get("baseline"),
        "budgets": state.get("budgets"),
        "budget_usage": state.get("budget_usage"),
        "checkpoints": state.get("checkpoints", []),
        "stages": {name: item.get("status") for name, item in stages.items()},
    }
    print(json.dumps(status, ensure_ascii=False, indent=2))
    return 0


def evidence_supports_field(field_hint, field):
    if not isinstance(field_hint, str) or not field_hint.strip():
        return False
    for part in field_hint.split(";"):
        hint = part.strip()
        if not hint:
            continue
        if hint == field or field.startswith(hint + "."):
            return True
    return False


def apply_diagnosis_action(action, confirmed_spec, allowed_fields, evidence_by_id=None):
    if not isinstance(action, dict):
        raise CaseConfigError("diagnosis action must be an object", 2)
    kind = action.get("action")
    if kind not in ("restore_confirmed_field", "request_human", "stop"):
        raise CaseConfigError("unsupported diagnosis action: %r" % kind, 2)
    if kind != "restore_confirmed_field":
        return action
    field = action.get("field")
    if field not in allowed_fields:
        raise CaseConfigError("diagnosis field is not allowed: %r" % field, 2)
    value = core.get_path(confirmed_spec, field)
    if not isinstance(value, dict):
        raise CaseConfigError("confirmed field not found: %s" % field, 2)
    if action.get("value") != value.get("value") or action.get("unit") != value.get("unit"):
        raise CaseConfigError("diagnosis value does not match the frozen confirmed field", 2)

    evidence_ids = action.get("evidence_ids")
    if not isinstance(evidence_ids, list) or not evidence_ids:
        raise CaseConfigError("diagnosis action requires evidence_ids", 2)
    if any(not isinstance(evidence_id, str) or not evidence_id.strip() for evidence_id in evidence_ids):
        raise CaseConfigError("diagnosis evidence_ids must be non-empty strings", 2)
    if not isinstance(evidence_by_id, dict) or not evidence_by_id:
        raise CaseConfigError("diagnosis evidence index is missing", 2)
    for evidence_id in evidence_ids:
        record = evidence_by_id.get(evidence_id)
        if not record:
            raise CaseConfigError("diagnosis evidence not found: %s" % evidence_id, 2)
        if not evidence_supports_field(record.get("field_hint"), field):
            raise CaseConfigError(
                "diagnosis evidence %s does not support field %s" % (evidence_id, field),
                2,
            )
    return action
