import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import sys
import tempfile
import unittest
from unittest.mock import patch

REPO = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO / "tools" / "repro"))
import repro_cli

CASE = REPO / "tools/paper_repro/examples/cases/diode_load_cs_4_3_1"
SPEC = REPO / "docs/reproduction/diode-load-cs-20261126/fixed_point_spec.example.json"


class DiodeCsRepeatRunTest(unittest.TestCase):
    def test_second_run_reads_only_its_own_psf(self):
        with tempfile.TemporaryDirectory() as temporary:
            workdir = Path(temporary).resolve()
            binaries = workdir / "bin"
            binaries.mkdir()
            scripts = {
                "srun": """#!/bin/sh
while [ "$#" -gt 0 ] && [ "$1" != bash ]; do shift; done
[ "$#" -gt 0 ] || exit 1
exec "$@"
""",
                "spectre": """#!/bin/sh
set -eu
while [ "$#" -gt 0 ] && [ "$1" != -raw ]; do shift; done
[ "$#" -ge 2 ]
mkdir -p "$2"
printf 'VALUE\\n"freq" 1\\n"net2" (1 0)\\n"net1" (-%s 0)\\nEND\\n' \
  "$CS_TEST_MAGNITUDE" > "$2/ac.ac"
printf 'spectre completes with 0 errors\\n'
""",
                "psf": """#!/bin/sh
set -eu
[ "$1" = -i ]
printf '%s\\n' "$2" >> "$CS_TEST_PSF_READS"
cat "$2"
""",
            }
            for name, content in scripts.items():
                executable = binaries / name
                executable.write_text(content, encoding="utf-8")
                executable.chmod(0o700)

            netlist = workdir / "netlist" / "input.scs"
            netlist.parent.mkdir()
            netlist.write_text("// repeat-run test\n", encoding="utf-8")

            runner = workdir / "run_once.py"
            shutil.copyfile(CASE / runner.name, runner)
            runtime = {
                "netlist_sha256": hashlib.sha256(netlist.read_bytes()).hexdigest(),
                "bias_si": {"VGS1": 0.9},
                "simulated_bias_si": {"VGS1": 0.9},
                "slurm_node": "fixture",
            }
            (workdir / "diode_cs_runtime.json").write_text(
                json.dumps(runtime), encoding="utf-8"
            )

            stale = workdir / "psf_python" / "ac.ac"
            stale.parent.mkdir()
            stale.write_text(
                'VALUE\n"freq" 1\n"net2" (1 0)\n"net1" (-99 0)\nEND\n',
                encoding="utf-8",
            )
            read_log = workdir / "psf_reads.txt"
            run_directories = []
            expected_reads = []

            for magnitude in (2, 3):
                gain = 20 * math.log10(magnitude)
                baseline = workdir / f"baseline-{magnitude}.json"
                baseline.write_text(json.dumps({
                    "measurement": "spectre_ac_voltage_transfer",
                    "metrics": {"gain_db_1hz": gain},
                }), encoding="utf-8")
                env = {
                    "PATH": str(binaries) + os.pathsep + os.environ["PATH"],
                    "CS_TEST_MAGNITUDE": str(magnitude),
                    "CS_TEST_PSF_READS": str(read_log),
                }
                with patch.dict(os.environ, env):
                    code, result = repro_cli.run_spec(
                        SPEC, runner, workdir, baseline=baseline,
                        regression_mode=True,
                    )
                self.assertEqual(code, 0, result)
                manifest = json.loads(
                    (workdir / "run_manifest.json").read_text(encoding="utf-8")
                )
                directory = manifest["result_freshness"]["directory"]
                run_directories.append(directory)
                expected_reads.append(str(workdir / directory / "psf_python" / "ac.ac"))
                self.assertEqual(read_log.read_text().splitlines(), expected_reads)

            self.assertNotEqual(*run_directories)
            self.assertIn("(-99 0)", stale.read_text())


if __name__ == "__main__":
    unittest.main()
