#!/usr/bin/env python3
"""Small desensitized runner used by the offline integration test."""
import shutil
from pathlib import Path

HERE = Path(__file__).resolve().parent
source = HERE / "metrics_candidate.json"
target = Path.cwd() / "metrics.json"
shutil.copyfile(str(source), str(target))
print("fake runner wrote metrics.json")