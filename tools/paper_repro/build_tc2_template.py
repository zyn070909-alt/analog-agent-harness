#!/usr/bin/env python3
"""Controlled adapter around an existing lab TC2_stage runnable directory.

The source template is read-only. The builder copies it to a new task directory,
removes stale simulation artifacts, applies confirmed specification fields, and
writes a verifiable build manifest.
"""

import argparse
import hashlib
import json
import math
import re
import shutil
import sys
from pathlib import Path


HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parents[1]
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


def verify_built_template(workdir, template_root, spec, lab_config):
    netlist_path = workdir / "netlist/input.scs"

    def read_netlist(path):
        text = path.read_text(encoding="utf-8")
        return re.sub(r"\\[ \t]*\r?\n[ \t]*", " ", text)

    def read_value(text, key):
        pattern = r"(?<!\w)" + re.escape(key) + r"\s*=\s*([^\s]+)"
        values = re.findall(pattern, text)
        if len(values) != 1:
            raise ValueError("%s: expected one assignment, found %d" % (key, len(values)))
        return values[0]

    def check(label, actual, expected, unit, *, actual_unit=None):
        if actual_unit is None:
            actual_unit = unit
        actual_si = repro_cli.normalize_quantity(actual, actual_unit)[0]
        expected_si = repro_cli.normalize_quantity(expected, unit)[0]
        if not math.isclose(actual_si, expected_si, rel_tol=1e-11):
            raise ValueError("readback mismatch: %s" % label)

    text = read_netlist(netlist_path)
    declarations = "\n".join(re.findall(r"^[ \t]*parameters[ \t]+.*$", text, re.M))
    parameters = json.loads((workdir / "parameters.json").read_text(encoding="utf-8"))

    # parameters.json stores normalized SI values, so validate under SI units.
    for key, actual_unit in (("Ib", "A"), ("Cc", "F"), ("Rz", "ohm")):
        item = spec["bias"][key]
        check(
            key,
            parameters[key],
            item["value"],
            item["unit"],
            actual_unit=actual_unit,
        )

    for key in ("W1", "W2", "L1", "L2"):
        item = spec["dimensions"][key]
        value = float(read_value(declarations, key))
        # patch_dimensions writes a unitless number in metres.
        check(key, value, item["value"], item["unit"], actual_unit="m")

    item = spec["test_conditions"]["temperature_c"]
    check("temperature", read_value(declarations, "temperature"), item["value"], item["unit"])

    def statement(name):
        return "\n".join(re.findall(r"^[ \t]*" + re.escape(name) + r"\b.*$", text, re.M))

    for field, instance, parameter, actual_unit in (
        ("vdd_v", "V0", "dc", "V"),
        ("input_amplitude_v", "V1", "mag", "V"),
        ("load_capacitance_f", "C1", "c", "F"),
    ):
        item = spec["test_conditions"][field]
        value = read_value(statement(instance), parameter)
        check(
            instance + "." + parameter,
            value,
            item["value"],
            item["unit"],
            actual_unit=actual_unit,
        )

    for analysis in ("ac", "noise"):
        line = statement(analysis)
        sweep = spec["sweep"][analysis]
        for key, field in (("start", "start_hz"), ("stop", "stop_hz")):
            check(analysis + "." + key, read_value(line, key), sweep[field], "Hz")
        if float(read_value(line, "dec")) != sweep["points_per_decade"]:
            raise ValueError("readback mismatch: %s.dec" % analysis)

    def connections(netlist):
        pattern = r"^[ \t]*(\w+)[ \t]+\(([^)\n]+)\)[ \t]+(\S+)"
        return [
            (name, tuple(nodes.split()), device)
            for name, nodes, device in re.findall(pattern, netlist, re.M)
        ]

    expected = connections(read_netlist(template_root / "netlist/input.scs"))
    actual = connections(text)
    if not expected or actual != expected:
        raise ValueError("device connections differ from the source template")

    library = lab_config["model_library"]
    corner = lab_config["corner_section"]
    if (spec["model"]["name"], spec["model"]["corner"]) != (library, corner):
        raise ValueError("model or corner differs from the lab configuration")
    root = Path(lab_config["model_root"]).resolve()
    section = re.compile(r"\bsection[ \t]*=[ \t]*(?:\w+_)?" + re.escape(corner) + r"\b")
    references = [
        reference
        for reference, tail in re.findall(r'^[ \t]*include[ \t]+"([^"]+)"([^\n]*)', text, re.M)
        if library in reference and section.search(tail)
    ]
    if not references:
        raise ValueError("model include with the configured corner was not found")
    for reference in references:
        resolved = (netlist_path.parent / reference).resolve()
        if root not in resolved.parents or not resolved.is_file():
            raise ValueError("model include does not resolve to a file under model_root")

    return len(actual)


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
    execution = spec.get("execution", {})
    if not isinstance(execution, dict):
        print("execution must be an object", file=sys.stderr)
        return 2
    supported_execution_fields = {
        "bias_map",
        "dimension_map",
        "element_map",
        "mapping_confirmed",
        "netlist",
        "netlist_parameter_map",
        "require_netlist_parameters",
        "require_psf_curves",
        "sweep_map",
    }
    unsupported_fields = sorted(execution.keys() - supported_execution_fields)
    if unsupported_fields:
        paths = ", ".join("execution." + field for field in unsupported_fields)
        print("unsupported fields: " + paths, file=sys.stderr)
        return 2

    validation = repro_cli.validate_spec(spec)
    regression_only = (
        regression_mode
        and not validation["missing"]
        and not validation["invalid"]
        and validation["unconfirmed"] == ["baseline_suitability_confirmed"]
    )
    if validation["status"] != "ok" and not regression_only:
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
    try:
        verify_netlist_template(workdir / "netlist" / "input.scs", lab_config)
        connection_count = verify_built_template(workdir, template_root, spec, lab_config)
    except (OSError, ValueError, KeyError, TypeError) as exc:
        print("build verification failed: %s" % exc, file=sys.stderr)
        return 3

    manifest = {
        "schema_version": "1.0",
        "status": "success",
        "template_id": "tc2_stage_existing_template",
        "template_version": "2026-11-23",
        "builder_name": "ye-liu-template-builder",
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
            {"name": "template_connection", "status": "success", "instance_count": connection_count},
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
    print("TC2_stage template built at %s" % task_dir)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
