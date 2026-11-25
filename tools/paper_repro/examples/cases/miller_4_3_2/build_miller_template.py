"""Build a confirmed regression task from the fixed laboratory Miller netlist."""
import argparse
import hashlib
import json
import math
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[3] / "repro"))
import repro_cli


def file_hash(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--spec", required=True, type=Path)
    parser.add_argument("--task-dir", required=True, type=Path)
    parser.add_argument("--lab-config", required=True, type=Path)
    args = parser.parse_args()
    spec = repro_cli.load_json(args.spec)
    lab = repro_cli.load_json(args.lab_config)
    locked = repro_cli.load_json(HERE / "base_spec.json")
    validation = repro_cli.validate_spec(spec, regression_mode=True)
    if not repro_cli.fixed_stb_netlist(spec) or validation["status"] != "ok":
        parser.exit(2, f"Invalid Miller specification: {validation}\n")
    if spec.get("workflow_mode") != "regression":
        parser.exit(2, "Miller baseline is provisional and requires regression mode\n")

    expected = repro_cli.validate_spec(locked)["normalized"]
    for group, fields in expected.items():
        for name, reference in fields.items():
            actual = validation["normalized"][group][name]["value_si"]
            if not math.isclose(actual, reference["value_si"], rel_tol=1e-12):
                parser.exit(2, f"{group}.{name} differs from the fixed netlist\n")
    for section in ("model", "measurement", "execution", "tolerance", "circuit"):
        confirmed = spec[section]
        if any(confirmed.get(key) != value for key, value in locked[section].items()
               if key not in ("confirmed", "mapping_confirmed")):
            parser.exit(2, f"{section} differs from the fixed case definition\n")
    for analysis, settings in locked["sweep"].items():
        if any(spec["sweep"][analysis].get(key) != value
               for key, value in settings.items() if key != "confirmed"):
            parser.exit(2, f"Unexpected sweep settings for {analysis}\n")

    source = Path(lab["template_root"]) / lab["netlist_filename"]
    digest = file_hash(source)
    if digest != lab["netlist_sha256"]:
        parser.exit(2, "VM netlist differs from the reviewed Miller export\n")
    root = args.task_dir.resolve()
    (root / "circuit-interface" / "netlist").mkdir(parents=True, exist_ok=False)
    workdir = root / "circuit-interface"
    shutil.copyfile(source, workdir / "netlist" / "input.scs")
    for filename in ("run_once.py", "extract_miller_stb.py"):
        shutil.copyfile(HERE / filename, workdir / filename)
    bias = {name: item["value_si"] for name, item in expected["bias"].items()}
    repro_cli.write_json(workdir / "parameters.json", bias)
    repro_cli.write_json(workdir / "repro_runtime_spec.json", {
        "netlist_sha256": digest, "bias_si": bias,
    })
    files = [{"path": str(path.relative_to(root)), "sha256": file_hash(path)}
             for path in sorted(workdir.rglob("*")) if path.is_file()]
    repro_cli.write_json(root / "build_manifest.json", {
        "schema_version": "1.0", "status": "success",
        "spec_sha256": file_hash(args.spec),
        "template_id": "FBH_2024/TB_2stageOTA_SMC",
        "input_netlist_sha256": digest,
        "run": {"workdir": "circuit-interface", "runner": "circuit-interface/run_once.py"},
        "generated_files": files,
        "warnings": [
            "Provisional STB reference; Figure 4-15 correspondence is unverified.",
            "Original run reported CMI-2441 for I2.M10 and repeated scale definitions.",
        ],
    })


if __name__ == "__main__":
    main()
