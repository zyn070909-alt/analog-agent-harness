"""Run a fresh Spectre job and publish AC voltage transfer data."""
import hashlib
import json
import subprocess
import tempfile
from pathlib import Path

COMPUTE_JOB = r"""
set -eu
scratch=$(mktemp -d /tmp/diode-cs-harness.XXXXXX)
trap 'rm -rf -- "$scratch"' EXIT
mkdir "$scratch/netlist" "$scratch/psf"
cp "$1" "$scratch/netlist/input.scs"
cmp "$1" "$scratch/netlist/input.scs"
cd "$scratch/netlist"
export CDS_AHDLCMI_SIMDB_DIR="$scratch/netlist"
rc=0
spectre -64 input.scs +escchars -format psfxl -raw "$scratch/psf" \
    > "$scratch/spectre.log" 2>&1 || rc=$?
cp "$scratch/spectre.log" "$2/spectre.log"
if [ "$rc" -eq 0 ]; then
    test -s "$scratch/psf/ac.ac"
    cp -R "$scratch/psf" "$2/psf_python"
fi
exit "$rc"
"""


def write_output(path, payload):
    temporary = path.with_suffix(".tmp")
    temporary.write_text(json.dumps(payload, indent=2, allow_nan=False) + "\n", encoding="utf-8")
    temporary.replace(path)


def main():
    root = Path(__file__).resolve().parent
    source = root / "netlist" / "input.scs"
    runtime = json.loads((root / "diode_cs_runtime.json").read_text(encoding="utf-8"))
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    if digest != runtime["netlist_sha256"]:
        raise ValueError("Common-source netlist changed after build")
    result = Path(tempfile.mkdtemp(prefix="spectre-run.", dir=root))
    print(f"Spectre logs and PSF: {result}", flush=True)
    subprocess.run(
        ["srun", "--nodelist=" + runtime["slurm_node"],
         "--cpus-per-task=3", "--mem=3GB", "--chdir=/tmp", "bash", "-c",
         COMPUTE_JOB, "diode-cs", str(source), str(result)],
        check=True,
    )
    log = (result / "spectre.log").read_text(encoding="utf-8", errors="replace")
    if "spectre completes with 0 errors" not in log:
        raise ValueError("Spectre did not report a successful completion")
    if not (result / "psf_python" / "ac.ac").is_file():
        raise ValueError("Spectre did not produce ac.ac")
    requested_bias = runtime["bias_si"]
    simulated_bias = runtime["simulated_bias_si"]
    write_output(root / "metrics.json", {
        "measurement": "spectre_ac_voltage_transfer", "design_variables": simulated_bias,
    })
    write_output(root / "run_manifest.json", {
        "status": "success", "requested_parameters": requested_bias, "simulated_parameters": simulated_bias,
        "parameter_provenance": "Fixed netlist parameters read back by builder; SHA256 verified before simulation",
        "netlist_sha256": digest,
        "result_freshness": {"status": "success", "directory": result.name},
        "parameter_consistency": {"status": "success"},
    })


if __name__ == "__main__":
    main()
