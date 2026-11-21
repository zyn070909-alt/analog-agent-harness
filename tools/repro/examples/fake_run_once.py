#!/usr/bin/env python3
"""Small desensitized runner used by the offline integration test."""
import json
import shutil
from pathlib import Path

HERE = Path(__file__).resolve().parent
source = HERE / "metrics_candidate.json"
target = Path.cwd() / "metrics.json"
shutil.copyfile(str(source), str(target))
metrics = json.loads(target.read_text(encoding="utf-8"))
design = metrics.get("design_variables", {})
manifest = {
    "status": "success",
    "requested_parameters": design,
    "simulated_parameters": design,
    "parameter_consistency": {"status": "success"},
    "result_freshness": {"status": "success"},
}
(Path.cwd() / "run_manifest.json").write_text(
    json.dumps(manifest, ensure_ascii=False, indent=2) + "\n",
    encoding="utf-8",
)
print("fake runner wrote metrics.json and run_manifest.json")