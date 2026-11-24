#!/usr/bin/env python3
"""Controlled adapter around an existing lab TC2_stage runnable directory.

The source template is read-only. The builder copies it to a new task directory,
removes stale simulation artifacts, applies confirmed specification fields, and
writes a verifiable build manifest.
"""

import argparse
import hashlib
import json
import re
import shutil
import sys
from pathlib import Path


HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parents[2]
sys.path.insert(0, str(REPO_ROOT / "tools" / "repro"))
import repro_cli  # noqa: E402


REQUIRED_TEMPLATE_FILES = (
    "run_once.py",
    "update_params.py",
    "run_simulation.py",
    "extract_metrics.py",
    "netlist/input.scs",
)
IGNORED_COPY_PATTERNS = (
    "metrics.json",
    "run_manifest.json",
    "psf_python",
    "_old_1123",
    ".repro_tool_backups",
    "*.log",
    "repro_runtime_spec.json",
    "candidate*",
    "diff.txt",
    "修改前后对照.md",
)


def sha256_file(path):
    digest = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def write_json(path, value):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        json.dumps(value, ensure_ascii=False, indent=2, allow_nan=False) + "\n",
        encoding="utf-8",
    )


def patch_dimensions(netlist_path, spec):
    execution = spec.get("execution", {})
    dimension_map = execution.get("dimension_map", {})
    if not dimension_map:
        raise ValueError("execution.dimension_map is required")
    text = Path(netlist_path).read_text(encoding="utf-8", errors="replace")
    patched = []
    for spec_name, net_name in dimension_map.items():
        item = spec.get("dimensions", {}).get(spec_name)
        if not isinstance(item, dict) or item.get("value") is None:
            raise ValueError("dimension %s has no value" % spec_name)
        if item.get("confirmed") is not True:
            raise ValueError("dimension %s is not confirmed" % spec_name)
        try:
            normalized_value, _normalized_unit, family = repro_cli.normalize_quantity(
                item["value"], item["unit"]
            )
        except ValueError as exc:
            raise ValueError("dimension %s: %s" % (spec_name, exc)) from exc
        if family != "length":
            raise ValueError("dimension %s must use a length unit" % spec_name)
        si_text = "{:.12g}".format(normalized_value)
        pattern = re.compile(
            r"(?<![A-Za-z0-9_])(" + re.escape(net_name) + r"\s*=\s*)([^\s\\]+)"
        )
        match = pattern.search(text)
        if not match:
            raise ValueError("dimension parameter %s not found in netlist" % net_name)
        text = pattern.sub(lambda m: m.group(1) + si_text, text, count=1)
        patched.append(net_name)
    Path(netlist_path).write_text(text, encoding="utf-8")
    return patched


def verify_netlist_template(netlist_path, lab_config):
    text = Path(netlist_path).read_text(encoding="utf-8", errors="replace")
    library = lab_config.get("model_library")
    corner = lab_config.get("corner_section")
    if library and library not in text:
        raise ValueError("model library %s not found in netlist" % library)
    if corner:
        corner_pattern = re.compile(r"section=(?:[A-Za-z0-9_]+_)?" + re.escape(corner) + r"\b")
        if not corner_pattern.search(text):
            raise ValueError("corner section %s not found in netlist" % corner)
    missing = [
        item for item in lab_config.get("required_netlist_substrings", [])
        if item not in text
    ]
    if missing:
        raise ValueError("required netlist substrings missing: %s" % missing)
    model_root = lab_config.get("model_root")
    if model_root and not Path(model_root).exists():
        raise ValueError("lab model_root does not exist: %s" % model_root)


def collect_files(root, base):
    result = []
    for path in sorted(Path(root).rglob("*")):
        if path.is_file():
            result.append({
                "path": str(path.relative_to(base)),
                "sha256": sha256_file(path),
            })
    return result


def applied_fields(spec):
    provenance = spec.get("_paper_repro", {}).get("field_provenance", {})
    result = {}
    for path, record in provenance.items():
        value = repro_cli.get_path(spec, path)
        if isinstance(value, dict):
            value = value.get("value")
        result[path] = {
            "value": value,
            "source_type": record.get("source_type"),
            "evidence_ids": record.get("evidence_ids", []),
        }
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--spec", required=True)
    parser.add_argument("--task-dir", required=True)
    parser.add_argument("--lab-config", required=True)
    args = parser.parse_args()

    spec_path = Path(args.spec).resolve()
    task_dir = Path(args.task_dir).resolve()
    lab_config_path = Path(args.lab_config).resolve()
    if task_dir.exists() and any(task_dir.iterdir()):
        print("task-dir is not empty: %s" % task_dir, file=sys.stderr)
        return 2
    if not spec_path.is_file() or not lab_config_path.is_file():
        print("missing spec or lab config", file=sys.stderr)
        return 2

    spec = json.loads(spec_path.read_text(encoding="utf-8"))
    lab_config = json.loads(lab_config_path.read_text(encoding="utf-8"))
    regression_mode = spec.get("workflow_mode") == "regression"
    validation = repro_cli.validate_spec(spec, regression_mode=regression_mode)
    if validation["status"] != "ok":
        print(json.dumps({"error": "spec validation failed", "validation": validation}, ensure_ascii=False), file=sys.stderr)
        return 2

    template_root = Path(lab_config.get("template_root", "")).resolve()
    if not template_root.is_dir():
        print("template_root not found: %s" % template_root, file=sys.stderr)
        return 2
    missing = [name for name in REQUIRED_TEMPLATE_FILES if not (template_root / name).is_file()]
    if missing:
        print("template is missing required files: %s" % missing, file=sys.stderr)
        return 2

    task_dir.mkdir(parents=True, exist_ok=True)
    workdir = task_dir / "circuit-interface"
    shutil.copytree(
        template_root,
        workdir,
        ignore=shutil.ignore_patterns(*IGNORED_COPY_PATTERNS),
    )

    for stale in ("metrics.json", "run_manifest.json", "psf_python", ".repro_tool_backups", "_old_1123"):
        target = workdir / stale
        if target.is_dir():
            shutil.rmtree(target)
        elif target.exists():
            target.unlink()

    patched_dimensions = patch_dimensions(workdir / "netlist" / "input.scs", spec)
    execution_context = repro_cli.apply_execution_spec(spec, workdir)
    verify_netlist_template(workdir / "netlist" / "input.scs", lab_config)

    manifest = {
        "schema_version": "1.0",
        "status": "success",
        "template_id": "tc2_stage_existing_template",
        "template_version": "2026-11-23",
        "builder_name": "paper-repro-fallback-template-builder",
        "spec_sha256": sha256_file(spec_path),
        "lab_config_sha256": sha256_file(lab_config_path),
        "lab_config_id": lab_config.get("lab_config_id"),
        "template_root_id": lab_config.get("template_root_id"),
        "applied_fields": applied_fields(spec),
        "patched_dimensions": patched_dimensions,
        "execution": execution_context,
        "rejected_fields": [],
        "fixed_connections": [
            {
                "item": "circuit_and_testbench_topology",
                "value": "copied_from_lab_template",
                "source": "template_root",
            }
        ],
        "generated_files": collect_files(workdir, task_dir),
        "checks": [
            {"name": "spec_validation", "status": "success"},
            {"name": "parameter_consistency", "status": "success"},
            {"name": "dimension_mapping", "status": "success"},
            {"name": "model_reference", "status": "success"},
        ],
        "run": {
            "workdir": "circuit-interface",
            "runner": "circuit-interface/run_once.py",
        },
        "environment": {
            "mode": "existing_lab_template_copy",
            "real_spectre": True,
        },
        "warnings": [
            "The task directory contains a copy of restricted lab template files; do not commit it."
        ],
    }
    write_json(task_dir / "build_manifest.json", manifest)
    print("fallback template built at %s" % task_dir)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())