"""Build a fixed-design-point regression run for the diode-loaded CS case."""
import argparse
import hashlib
import math
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[3] / "repro"))
import repro_cli


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--spec", required=True, type=Path)
    parser.add_argument("--task-dir", required=True, type=Path)
    parser.add_argument("--lab-config", required=True, type=Path)
    args = parser.parse_args()

    spec = repro_cli.load_json(args.spec)
    lab = repro_cli.load_json(args.lab_config)
    validation = repro_cli.validate_spec(spec, regression_mode=True)
    if (spec.get("case_id") != "diode_load_cs_4_3_1"
            or spec.get("workflow_mode") != "regression"
            or validation["status"] != "ok"):
        parser.exit(2, f"Invalid fixed-point common-source specification: {validation}\n")

    expected = {
        "dimensions": {"W0": 2e-6, "L0": 1e-6, "W1": 2e-6, "L1": 1e-6},
        "bias": {"vin_dc_v": 0.9},
        "test_conditions": {
            "vdd_v": 3.3, "load_capacitance_f": 4e-12,
            "temperature_c": 27, "input_amplitude_v": 1,
        },
    }
    for group, fields in expected.items():
        for name, reference in fields.items():
            actual = validation["normalized"][group][name]["value_si"]
            if not math.isclose(actual, reference, rel_tol=1e-12):
                parser.exit(2, f"{group}.{name} differs from the direct-run design point\n")

    measurement = spec["measurement"]
    if (measurement.get("mode"), measurement.get("input_node"),
            measurement.get("output_node"), measurement.get("reference_frequency_hz")) != (
            "spectre_ac_voltage_transfer", "net2", "net1", 1.0):
        parser.exit(2, "Expected 1 Hz AC voltage transfer from net2 to net1\n")

    ac = spec["sweep"]["ac"]
    if (ac["start_hz"], ac["stop_hz"], ac["points_per_decade"]) != (1, 1e9, 10):
        parser.exit(2, "AC sweep differs from the direct-run netlist\n")

    execution = spec["execution"]
    if execution.get("bias_map") != {"vin_dc_v": "VGS1"} or execution.get("netlist"):
        parser.exit(2, "Expected VGS1 bias readback and no automatic netlist rewriting\n")

    source = Path(lab["netlist_path"])
    digest = sha256(source)
    if digest != lab["netlist_sha256"]:
        parser.exit(2, "Netlist SHA256 differs from the reviewed direct-run input\n")

    root = args.task_dir.resolve()
    workdir = root / "circuit-interface"
    (workdir / "netlist").mkdir(parents=True, exist_ok=False)
    shutil.copyfile(source, workdir / "netlist" / "input.scs")
    shutil.copyfile(HERE / "run_once.py", workdir / "run_once.py")

    bias = {"VGS1": expected["bias"]["vin_dc_v"]}
    repro_cli.write_json(workdir / "parameters.json", bias)
    repro_cli.write_json(workdir / "diode_cs_runtime.json", {
        "netlist_sha256": digest,
        "bias_si": bias,
        "slurm_node": lab["slurm_node"],
    })
    files = [
        {"path": str(path.relative_to(root)), "sha256": sha256(path)}
        for path in sorted(workdir.rglob("*")) if path.is_file()
    ]
    repro_cli.write_json(root / "build_manifest.json", {
        "schema_version": "1.0",
        "status": "success",
        "spec_sha256": sha256(args.spec),
        "template_id": "EDA_OP_test/CS_diodeload",
        "input_netlist_sha256": digest,
        "run": {"workdir": "circuit-interface", "runner": "circuit-interface/run_once.py"},
        "generated_files": files,
        "warnings": ["Direct Spectre run reported repeated scale definitions."],
    })


if __name__ == "__main__":
    main()
