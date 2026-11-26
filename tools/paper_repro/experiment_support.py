"""Shared support for controlled closed-loop repair experiments."""

import json
import re
from datetime import datetime, timezone
from pathlib import Path


def utc_now():
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def append_call(
    task_dir,
    kind,
    phase,
    provider,
    return_code,
    success,
    command=None,
    output=None,
    error=None,
    fixture_used=False,
):
    """Append one actual external-call attempt to the task-local call ledger."""
    task_dir = Path(task_dir)
    task_dir.mkdir(parents=True, exist_ok=True)
    path = task_dir / "calls.jsonl"
    existing = read_calls(task_dir)
    record = {
        "seq": len(existing) + 1,
        "recorded_at": utc_now(),
        "kind": kind,
        "phase": phase,
        "provider": provider,
        "return_code": return_code,
        "success": bool(success),
        "fixture_used": bool(fixture_used),
        "command": command,
        "output": output,
        "error": error,
    }
    with path.open("a", encoding="utf-8") as stream:
        stream.write(json.dumps(record, ensure_ascii=False, sort_keys=True) + "\n")
    return record


def read_calls(task_dir):
    path = Path(task_dir) / "calls.jsonl"
    if not path.is_file():
        return []
    calls = []
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.strip():
            calls.append(json.loads(line))
    return calls


def summarize_calls(task_dir):
    summary = {
        "llm": {"total": 0, "success": 0, "failure": 0, "fixture": 0},
        "simulation": {"total": 0, "success": 0, "failure": 0},
    }
    for call in read_calls(task_dir):
        kind = call.get("kind")
        if kind not in summary:
            continue
        entry = summary[kind]
        entry["total"] += 1
        if call.get("success"):
            entry["success"] += 1
        else:
            entry["failure"] += 1
        if kind == "llm" and call.get("fixture_used"):
            entry["fixture"] += 1
    return summary


def phase_call_count(task_dir, kind, phase):
    return sum(
        1
        for call in read_calls(task_dir)
        if call.get("kind") == kind and call.get("phase") == phase
    )


def load_lab_config(case):
    path = case.get("_resolved", {}).get("lab_config")
    if not path or not Path(path).is_file():
        raise ValueError("lab config is missing")
    lab_config = json.loads(Path(path).read_text(encoding="utf-8"))
    if lab_config.get("allowed_model_paths"):
        return lab_config

    template_root = lab_config.get("template_root")
    if not template_root or not Path(template_root).is_dir():
        raise ValueError(
            "allowed_model_paths is missing and template_root cannot provide the lab path"
        )
    netlist_path = Path(template_root) / "netlist" / "input.scs"
    if not netlist_path.is_file():
        raise ValueError("template netlist is missing: %s" % netlist_path)
    references = {
        item["reference"] for item in model_reference_lines(
            netlist_path.read_text(encoding="utf-8"), lab_config
        )
    }
    if len(references) != 1:
        raise ValueError(
            "lab template must provide exactly one model path for the configured corner"
        )
    reference = next(iter(references))
    model_root = lab_config.get("model_root")
    if not model_root:
        raise ValueError("lab config model_root is missing")
    root = Path(model_root).expanduser().resolve()
    resolved = Path(reference).expanduser()
    if not resolved.is_absolute():
        resolved = (netlist_path.parent / resolved).resolve()
    else:
        resolved = resolved.resolve()
    if root not in resolved.parents or not resolved.is_file():
        raise ValueError("lab template model path is not valid under model_root")
    lab_config["allowed_model_paths"] = [{
        "id": "lab_template_model_%s" % lab_config.get("model_library", "model"),
        "path": reference,
        "source": "lab_template",
    }]
    return lab_config


def allowed_model_paths(lab_config):
    raw = lab_config.get("allowed_model_paths", [])
    if not isinstance(raw, list):
        raise ValueError("allowed_model_paths must be an array")
    result = []
    seen_ids = set()
    seen_paths = set()
    for index, item in enumerate(raw):
        if not isinstance(item, dict):
            raise ValueError("allowed_model_paths[%d] must be an object" % index)
        path_id = item.get("id")
        path = item.get("path")
        if not isinstance(path_id, str) or not path_id.strip():
            raise ValueError("allowed model path id is missing")
        if not isinstance(path, str) or not path.strip():
            raise ValueError("allowed model path is missing")
        if path_id in seen_ids:
            raise ValueError("duplicate allowed model path id: %s" % path_id)
        normalized = str(Path(path).expanduser().resolve())
        if normalized in seen_paths:
            raise ValueError("duplicate allowed model path: %s" % path)
        seen_ids.add(path_id)
        seen_paths.add(normalized)
        result.append({
            "id": path_id,
            "path": path,
            "resolved_path": normalized,
            "source": item.get("source", "lab_config"),
        })
    return result


def allowed_model_path_by_id(lab_config, path_id):
    for item in allowed_model_paths(lab_config):
        if item["id"] == path_id:
            return item
    raise ValueError("model path id is not allowed: %s" % path_id)


def _model_include_pattern(lab_config):
    library = lab_config.get("model_library")
    corner = lab_config.get("corner_section")
    if not isinstance(library, str) or not library:
        raise ValueError("lab config model_library is missing")
    if not isinstance(corner, str) or not corner:
        raise ValueError("lab config corner_section is missing")
    return re.compile(
        r'^([ \t]*include[ \t]+")([^"]+)(".*section[ \t]*=[ \t]*'
        + re.escape(corner)
        + r"\b.*)$",
        re.M,
    )


def model_reference_lines(text, lab_config):
    pattern = _model_include_pattern(lab_config)
    return [
        {"reference": match.group(2), "start": match.start(), "end": match.end()}
        for match in pattern.finditer(text)
    ]


def validate_model_references(netlist_path, lab_config):
    netlist_path = Path(netlist_path)
    text = netlist_path.read_text(encoding="utf-8")
    lines = model_reference_lines(text, lab_config)
    allowed = allowed_model_paths(lab_config)
    allowed_by_path = {item["resolved_path"]: item for item in allowed}
    model_root = lab_config.get("model_root")
    if not isinstance(model_root, str) or not model_root:
        raise ValueError("lab config model_root is missing")
    model_root_path = Path(model_root).expanduser().resolve()
    checks = []
    errors = []
    if not lines:
        errors.append("model include with the configured corner was not found")
    for index, line in enumerate(lines, start=1):
        raw = line["reference"]
        resolved = Path(raw).expanduser()
        if not resolved.is_absolute():
            resolved = (netlist_path.parent / resolved).resolve()
        else:
            resolved = resolved.resolve()
        path_id = allowed_by_path.get(str(resolved), {}).get("id")
        exists = resolved.is_file()
        within_root = model_root_path == resolved.parent or model_root_path in resolved.parents
        allowed_path = path_id is not None
        checks.append({
            "index": index,
            "reference": raw,
            "resolved_reference": str(resolved),
            "path_id": path_id,
            "allowed": allowed_path,
            "exists": exists,
            "within_model_root": within_root,
        })
        if not allowed_path:
            errors.append("model include is not in allowed_model_paths")
        if not exists:
            errors.append("model include does not exist: %s" % raw)
        if not within_root:
            errors.append("model include does not resolve under model_root: %s" % raw)
    return {
        "status": "PASS" if not errors else "FAIL",
        "model_library": lab_config.get("model_library"),
        "corner_section": lab_config.get("corner_section"),
        "model_root": str(model_root_path),
        "allowed_paths": allowed,
        "checks": checks,
        "errors": errors,
    }


def inject_model_path_fault(netlist_path, lab_config, invalid_reference):
    netlist_path = Path(netlist_path)
    text = netlist_path.read_text(encoding="utf-8")
    lines = model_reference_lines(text, lab_config)
    if not lines:
        raise ValueError("model include with the configured corner was not found")
    before = lines[0]["reference"]
    pattern = _model_include_pattern(lab_config)
    replaced = False

    def replace_once(match):
        nonlocal replaced
        if replaced:
            return match.group(0)
        replaced = True
        return match.group(1) + invalid_reference + match.group(3)

    patched = pattern.sub(replace_once, text)
    if not replaced:
        raise ValueError("model path fault injection failed")
    netlist_path.write_text(patched, encoding="utf-8")
    validation = validate_model_references(netlist_path, lab_config)
    return {
        "kind": "model_reference_path",
        "field": "model_reference",
        "before": before,
        "injected_value": invalid_reference,
        "target": str(netlist_path),
        "validation": validation,
    }


def repair_model_reference(netlist_path, lab_config, path_id):
    entry = allowed_model_path_by_id(lab_config, path_id)
    netlist_path = Path(netlist_path)
    text = netlist_path.read_text(encoding="utf-8")
    pattern = _model_include_pattern(lab_config)
    before = [match.group(2) for match in pattern.finditer(text)]
    text = pattern.sub(lambda match: match.group(1) + entry["path"] + match.group(3), text)
    netlist_path.write_text(text, encoding="utf-8")
    validation = validate_model_references(netlist_path, lab_config)
    if validation["status"] != "PASS":
        raise ValueError("model path repair validation failed: %s" % validation["errors"])
    return {
        "path_id": entry["id"],
        "before": before,
        "after": entry["path"],
        "validation": validation,
    }
