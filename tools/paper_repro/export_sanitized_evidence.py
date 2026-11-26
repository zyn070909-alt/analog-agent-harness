#!/usr/bin/env python3
"""Export a shareable, sanitized evidence package from paper_repro tasks."""

import argparse
import hashlib
import json
import re
from pathlib import Path


def sha256_file(path):
    digest = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def is_absolute_path(value):
    return (
        isinstance(value, str)
        and (
            value.startswith("/")
            or value.startswith("\\\\")
            or re.match(r"^[A-Za-z]:[\\/]", value) is not None
        )
    )


_EMBEDDED_PATH = re.compile(
    r"(?<![\w>])(?:[A-Za-z]:[\\/][^\s\"'<>]+|\\\\[^\s\"'<>]+|/(?:home|project|opt|tmp|var|data|Users|root|mnt|usr|workspace|invalid)/[^\s\"'<>]+)"
)


def sanitize_string(value):
    if not isinstance(value, str):
        return value
    if is_absolute_path(value):
        name = re.split(r"[\\/]", value.rstrip("\\/"))[-1] or "path"
        return "<REDACTED_PATH>/" + name
    return _EMBEDDED_PATH.sub("<REDACTED_PATH>", value)


def sanitize_json(value):
    if isinstance(value, dict):
        return {key: sanitize_json(item) for key, item in value.items()}
    if isinstance(value, list):
        return [sanitize_json(item) for item in value]
    return sanitize_string(value)


def load_json(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def write_json(path, value):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        json.dumps(value, ensure_ascii=False, indent=2, allow_nan=False) + "\n",
        encoding="utf-8",
    )


def artifact_path(record, suffix):
    for item in record.get("artifacts", []):
        candidate = item.get("path", "")
        if candidate.endswith(suffix):
            return candidate
    return None


def make_calls_record(task_dir, record, run_result):
    stages = record.get("stages", {})
    llm_stage = stages.get("llm_extraction", {})
    openai_artifact = artifact_path(llm_stage, "llm/openai_last_message.json")
    fixture_artifact = artifact_path(llm_stage, "llm/fixture_last_message.json")
    if openai_artifact:
        provider = "openai_compatible"
        artifact = openai_artifact
    elif fixture_artifact:
        provider = "fixture"
        artifact = fixture_artifact
    else:
        provider = "unknown"
        artifact = None
    if artifact:
        artifact_file = Path(task_dir) / artifact
        artifact_sha = sha256_file(artifact_file) if artifact_file.is_file() else None
    else:
        artifact_sha = None

    simulation_stage = stages.get("simulation", {})
    command = simulation_stage.get("command")
    if isinstance(command, list):
        command = [sanitize_string(item) for item in command]
    else:
        command = None
    return {
        "llm": {
            "provider": provider,
            "return_code": llm_stage.get("return_code"),
            "artifact": artifact,
            "sha256": artifact_sha,
        },
        "runner": {
            "command": command,
            "return_code": simulation_stage.get("return_code"),
            "runner_return_code": run_result.get("runner_return_code"),
        },
    }


def checkpoint_manifest(task_dir, record):
    diagnosis = record.get("diagnosis", {})
    checkpoint_id = diagnosis.get("checkpoint_id")
    if not checkpoint_id:
        return None
    root = Path(task_dir) / "diagnosis" / "checkpoints" / checkpoint_id / "circuit-interface"
    if not root.is_dir():
        return {
            "checkpoint_id": checkpoint_id,
            "exists": False,
            "files": [],
        }
    files = []
    for path in sorted(root.rglob("*")):
        if path.is_file():
            files.append({
                "path": path.relative_to(root).as_posix(),
                "sha256": sha256_file(path),
                "size": path.stat().st_size,
            })
    return {
        "checkpoint_id": checkpoint_id,
        "exists": True,
        "files": files,
    }


def export_task(source, destination):
    source = Path(source).resolve()
    record_path = source / "task_record.json"
    run_path = source / "run" / "run_result.json"
    comparison_path = source / "output" / "comparison.json"
    for required in (record_path, run_path, comparison_path):
        if not required.is_file():
            raise SystemExit("task artifact not found: %s" % required)

    record = load_json(record_path)
    run_result = load_json(run_path)
    comparison = load_json(comparison_path)

    write_json(destination / "task_record.json", sanitize_json(record))
    write_json(destination / "calls.json", make_calls_record(source, record, run_result))
    write_json(destination / "run_result.json", sanitize_json(run_result))
    write_json(destination / "comparison.json", sanitize_json(comparison))

    diagnosis = record.get("diagnosis", {})
    if diagnosis:
        for name in ("error.json", "action.json"):
            source_file = source / "diagnosis" / name
            if source_file.is_file():
                write_json(destination / "diagnosis" / name, sanitize_json(load_json(source_file)))
        write_json(
            destination / "diagnosis" / "diff.json",
            sanitize_json(diagnosis.get("diff", {})),
        )
        manifest = checkpoint_manifest(source, record)
        if manifest is not None:
            write_json(destination / "diagnosis" / "checkpoint_manifest.json", manifest)
    return record


def main(argv=None):
    parser = argparse.ArgumentParser(description="Export sanitized paper_repro task evidence")
    parser.add_argument("--normal-task", required=True)
    parser.add_argument("--cc-task", required=True)
    parser.add_argument("--miller-task", required=True)
    parser.add_argument("--output", required=True)
    args = parser.parse_args(argv)

    output = Path(args.output).resolve()
    if output.exists():
        raise SystemExit("output already exists: %s" % output)
    output.mkdir(parents=True)

    task_specs = (
        ("normal_tc2", args.normal_task),
        ("cc_error", args.cc_task),
        ("miller_4_3_2", args.miller_task),
    )
    records = {}
    for name, source in task_specs:
        records[name] = export_task(source, output / name)

    readme = """# Sanitized Harness v0.2 Evidence

This package contains shareable task summaries only.

- `task_record.json`: sanitized task record and stage/artifact metadata.
- `calls.json`: LLM provider, LLM return code, runner command and return code.
- `run_result.json`: sanitized real run result and comparison.
- `comparison.json`: five-metric baseline comparison.
- `cc_error/diagnosis/`: diagnosis input, action, diff and checkpoint file manifest.

No netlist, PSF, process library, API key, SSH key or full Spectre log is included.
Absolute private paths are replaced with `<REDACTED_PATH>/<basename>`.
"""
    (output / "README.md").write_text(readme, encoding="utf-8")

    lines = []
    for path in sorted(output.rglob("*")):
        if path.is_file() and path.name != "SHA256SUMS.txt":
            lines.append("%s  %s" % (sha256_file(path), path.relative_to(output).as_posix()))
    (output / "SHA256SUMS.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(json.dumps({
        "status": "success",
        "output": str(output),
        "tasks": list(records),
    }, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
