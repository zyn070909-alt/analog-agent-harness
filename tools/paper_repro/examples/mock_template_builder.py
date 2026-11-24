#!/usr/bin/env python3
"""Desensitized template builder implementing the agreed task-local contract."""

import argparse
import hashlib
import json
import os
import shutil
import sys
from pathlib import Path


HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parents[2]
sys.path.insert(0, str(REPO_ROOT / "tools" / "repro"))
import repro_cli  # noqa: E402


def sha256_file(path):
    digest = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def write_json(path, value):
    Path(path).write_text(
        json.dumps(value, ensure_ascii=False, indent=2, allow_nan=False) + "\n",
        encoding="utf-8",
    )


def value_of(spec, section, field):
    return spec[section][field]["value"]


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
    if spec.get("unsupported_template_fields"):
        print("unsupported_template_fields must be empty", file=sys.stderr)
        return 2

    task_dir.mkdir(parents=True, exist_ok=True)
    workdir = task_dir / "circuit-interface"
    netlist_dir = workdir / "netlist"
    netlist_dir.mkdir(parents=True)

    params = {
        "Ib": value_of(spec, "bias", "Ib"),
        "Cc": value_of(spec, "bias", "Cc"),
        "Rz": value_of(spec, "bias", "Rz"),
    }
    write_json(workdir / "parameters.json", params)

    temperature = value_of(spec, "test_conditions", "temperature_c")
    vdd = value_of(spec, "test_conditions", "vdd_v")
    amplitude = value_of(spec, "test_conditions", "input_amplitude_v")
    cl = value_of(spec, "test_conditions", "load_capacitance_f")
    ac = spec["sweep"]["ac"]
    noise = spec["sweep"]["noise"]
    netlist = (
        "parameters temperature=%s VDD=%s CL=%s\n"
        "V0 (VDD 0) vsource dc=%s type=dc\n"
        "C1 (Vout 0) capacitor c=%s\n"
        "V1 (ip 0) vsource dc=2.2 mag=%s type=dc\n"
        "C2 (in 0) capacitor c=1p\n"
        "ac start=%s stop=%s dec=%s\n"
        "noise start=%s stop=%s dec=%s\n"
    ) % (
        temperature, vdd, cl, vdd, cl, amplitude,
        ac["start_hz"], ac["stop_hz"], ac["points_per_decade"],
        noise["start_hz"], noise["stop_hz"], noise["points_per_decade"],
    )
    (netlist_dir / "input.scs").write_text(netlist, encoding="utf-8")

    shutil.copy2(HERE / "mock_run_once.py", workdir / "run_once.py")
    shutil.copy2(HERE / "mock_metrics_template.json", workdir / ".mock_metrics_template.json")

    if os.environ.get("PAPER_REPRO_SEED_STALE") == "1":
        write_json(workdir / "metrics.json", {"stale": True})
        write_json(workdir / "run_manifest.json", {"status": "stale"})
        old = 946684800
        os.utime(workdir / "metrics.json", (old, old))
        os.utime(workdir / "run_manifest.json", (old, old))

    provenance = spec.get("_paper_repro", {}).get("field_provenance", {})
    applied = {}
    for path, record in provenance.items():
        applied[path] = {
            "value": repro_cli.get_path(spec, path)["value"] if repro_cli.get_path(spec, path) and isinstance(repro_cli.get_path(spec, path), dict) else repro_cli.get_path(spec, path),
            "source_type": record.get("source_type"),
            "evidence_ids": record.get("evidence_ids", []),
        }

    generated = [
        "circuit-interface/parameters.json",
        "circuit-interface/netlist/input.scs",
        "circuit-interface/run_once.py",
        "circuit-interface/.mock_metrics_template.json",
    ]
    manifest = {
        "schema_version": "1.0",
        "status": "success",
        "template_id": "tc2_stage_mock",
        "template_version": "0.1",
        "builder_name": "paper-repro-mock-template-builder",
        "spec_sha256": sha256_file(spec_path),
        "lab_config_sha256": sha256_file(lab_config_path),
        "lab_config_id": lab_config.get("lab_config_id"),
        "applied_fields": applied,
        "rejected_fields": [],
        "fixed_connections": [
            {"item": "V1.dc", "value": "2.2 V", "source": "template_fixed"},
            {"item": "C2.c", "value": "1 pF", "source": "template_fixed"},
        ],
        "generated_files": [
            {"path": rel, "sha256": sha256_file(task_dir / rel)}
            for rel in generated
        ],
        "checks": [
            {"name": "parameter_consistency", "status": "success"},
            {"name": "model_reference", "status": "mocked"},
            {"name": "template_connection", "status": "mocked"},
        ],
        "run": {
            "workdir": "circuit-interface",
            "runner": "circuit-interface/run_once.py",
        },
        "environment": {"mode": "desensitized", "real_spectre": False},
        "warnings": ["desensitized builder does not invoke Spectre or validate restricted model files"],
    }
    write_json(task_dir / "build_manifest.json", manifest)
    print("template built at %s" % task_dir)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())