"""Build a fixed-design-point regression run for the diode-loaded CS case."""
import argparse
import hashlib
import math
import re
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[3] / "repro"))
import repro_cli


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_netlist_parameters(text, expected, digest):
    """Read declared dimensions and source/load values from the fixed export."""
    text = re.sub(r"\\\r?\n", " ", text)
    lines = [line.split("//", 1)[0].strip() for line in text.splitlines()]
    suffix_scale = {"": 1.0, "u": 1e-6, "n": 1e-9, "p": 1e-12}
    numeric = r"[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?"

    def unique(items, label):
        if len(items) != 1:
            raise ValueError(f"{label}: expected exactly one declaration")
        return items[0]

    def assignment(line, name):
        pattern = rf"(?:^|\s){re.escape(name)}\s*=\s*(.*?)(?=\s+\w+\s*=|$)"
        return unique(re.findall(pattern, line), name).strip()

    def instance(name, nodes, model=None):
        line = unique(
            [line for line in lines if re.match(rf"^{name}\s*\(", line)],
            name,
        )
        match = re.match(rf"^{name}\s*\(([^)]*)\)\s+(\w+)", line)
        if (not match or match[1].split() != nodes
                or (model is not None and match[2] != model)):
            raise ValueError(f"{name}: unexpected connection or model")
        return line

    def value(token):
        match = re.fullmatch(rf"({numeric})([unp]?)", token)
        if not match:
            raise ValueError("unsupported numeric literal in fixed netlist")
        result = float(match[1]) * suffix_scale[match[2]]
        if not math.isfinite(result):
            raise ValueError("non-finite value in fixed netlist")
        return result

    def top_parameter(name):
        declarations = [line for line in lines
                        if re.match(r"^parameters\s", line)
                        and re.search(rf"\s{re.escape(name)}\s*=", line)]
        return value(assignment(unique(declarations, name), name))

    def instance_value(name, nodes, model, field, parameter=None):
        token = assignment(instance(name, nodes, model), field)
        if parameter is not None:
            expression = re.sub(r"\s+", "", token)
            if expression in (parameter, f"(({parameter})/(1))"):
                return top_parameter(parameter)
        return value(token)

    m0 = ("M0", ["net1", "net2", "0", "0"], "n33_mis_ckt")
    m1 = ("M1", ["net1", "net1", "net6", "net6"], "p33_mis_ckt")
    v1 = ("V1", ["net2", "0"], "vsource")
    v0 = ("V0", ["net6", "0"], "vsource")
    c0 = ("C0", ["net1", "0"], "capacitor")
    locations = {
        "dimensions.W0": (*m0, "w", "W1"),
        "dimensions.L0": (*m0, "l", "L1"),
        "dimensions.W1": (*m1, "w", "W2"),
        "dimensions.L1": (*m1, "l", "L2"),
        "bias.vin_dc_v": (*v1, "dc", "VGS1"),
        "test_conditions.vdd_v": (*v0, "dc"),
        "test_conditions.load_capacitance_f": (*c0, "c"),
        "test_conditions.input_amplitude_v": (*v1, "mag"),
    }

    rows = {}
    for field, location in locations.items():
        group, name = field.split(".", 1)
        reference = expected[group][name]
        row = {"expected_si": reference, "actual_si": None, "status": "failed"}
        try:
            row["actual_si"] = instance_value(*location)
            if math.isclose(row["actual_si"], reference, rel_tol=1e-12):
                row["status"] = "success"
        except ValueError as error:
            row["error"] = str(error)
        rows[field] = row
    return {
        "status": "success" if all(row["status"] == "success" for row in rows.values())
                  else "failed",
        "netlist_sha256": digest,
        "dimension_basis": "declared instance dimensions before simulator scale",
        "fields": rows,
    }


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
    source_bytes = source.read_bytes()
    digest = hashlib.sha256(source_bytes).hexdigest()
    if digest != lab["netlist_sha256"]:
        parser.exit(2, "Netlist SHA256 differs from the reviewed direct-run input\n")

    root = args.task_dir.resolve()
    root.mkdir(parents=True, exist_ok=True)
    readback_report = read_netlist_parameters(source_bytes.decode("utf-8"), expected, digest)
    repro_cli.write_json(root / "parameter_readback.json", readback_report)
    if readback_report["status"] != "success":
        parser.exit(2, "Fixed netlist parameter check failed. See parameter_readback.json.\n")

    workdir = root / "circuit-interface"
    (workdir / "netlist").mkdir(parents=True, exist_ok=False)
    (workdir / "netlist" / "input.scs").write_bytes(source_bytes)
    shutil.copyfile(HERE / "run_once.py", workdir / "run_once.py")

    bias = {"VGS1": expected["bias"]["vin_dc_v"]}
    repro_cli.write_json(workdir / "parameters.json", bias)
    repro_cli.write_json(workdir / "diode_cs_runtime.json", {
        "netlist_sha256": digest,
        "bias_si": bias,
        "simulated_bias_si": {"VGS1": readback_report["fields"]["bias.vin_dc_v"]["actual_si"]},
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
        "parameter_readback": {"path": "parameter_readback.json",
                               "sha256": sha256(root / "parameter_readback.json")},
        "run": {"workdir": "circuit-interface", "runner": "circuit-interface/run_once.py"},
        "generated_files": files,
        "warnings": ["Direct Spectre run reported repeated scale definitions."],
    })


if __name__ == "__main__":
    main()
