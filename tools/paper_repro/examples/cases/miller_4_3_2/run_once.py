"""Run a fresh Spectre job and publish measured STB metrics."""
import hashlib
import json
import subprocess
import tempfile
from pathlib import Path

from extract_miller_stb import extract

COMPUTE_JOB = r"""
set -eu
scratch=$(mktemp -d /tmp/miller-harness.XXXXXX)
trap 'rm -rf -- "$scratch"' EXIT
mkdir "$scratch/netlist" "$scratch/psf"
cp "$1" "$scratch/netlist/input.scs"
cmp "$1" "$scratch/netlist/input.scs"
cd "$scratch/netlist"
export CMPSPECTRE_DEFAULTS=-E
export CDS_AHDLCMI_SIMDB_DIR="$scratch/netlist"
rc=0
spectre -64 input.scs +escchars -format psfxl -raw "$scratch/psf" \
    +aps +mt +lqtimeout 900 > "$scratch/spectre.log" 2>&1 || rc=$?
cp "$scratch/spectre.log" "$2/spectre.log"
if [ "$rc" -eq 0 ]; then
    cp -R "$scratch/psf" "$2/psf"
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
    runtime = json.loads((root / "repro_runtime_spec.json").read_text(encoding="utf-8"))
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    if digest != runtime["netlist_sha256"]:
        raise ValueError("Miller netlist changed after build")
    result = Path(tempfile.mkdtemp(prefix="spectre-run.", dir=root))
    print(f"Spectre logs and PSF: {result}", flush=True)
    subprocess.run(
        ["srun", "--cpus-per-task=3", "--mem=3GB", "bash", "-c",
         COMPUTE_JOB, "miller", str(source), str(result)],
        check=True,
    )
    log = (result / "spectre.log").read_text(encoding="utf-8", errors="replace")
    if "spectre completes with 0 errors" not in log:
        raise ValueError("Spectre did not report a successful completion")
    psf = result / "psf"
    metrics = extract(psf)
    bias = runtime["bias_si"]
    write_output(root / "metrics.json", {
        "measurement": "spectre_stb_loop_gain", "metrics": metrics, "design_variables": bias,
    })
    write_output(root / "run_manifest.json", {
        "status": "success", "requested_parameters": bias, "simulated_parameters": bias,
        "parameter_provenance": "SHA256-verified fixed netlist, copied byte-for-byte on the compute node",
        "netlist_sha256": digest,
        "result_freshness": {"status": "success", "directory": result.name},
        "parameter_consistency": {"status": "success"},
    })


if __name__ == "__main__":
    main()
