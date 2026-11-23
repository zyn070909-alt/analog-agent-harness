#!/usr/bin/env python3
"""Desensitized runner for the paper-to-repro integration test."""

import json
import math
import os
import re
from datetime import datetime, timezone
from pathlib import Path


BASE_DIR = Path(__file__).resolve().parent
SCALES = {"": 1.0, "p": 1e-12, "n": 1e-9, "u": 1e-6, "m": 1e-3, "k": 1e3, "meg": 1e6}


def parse_value(value):
    if isinstance(value, bool):
        raise ValueError("boolean is not a design value")
    if isinstance(value, (int, float)):
        return float(value)
    match = re.fullmatch(r"\s*([+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?)\s*(meg|[pnumk]?)\s*", str(value), re.I)
    if not match:
        raise ValueError("invalid design value: %r" % value)
    return float(match.group(1)) * SCALES[match.group(2).lower()]


def now():
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def main():
    if os.environ.get("MOCK_RUNNER_NO_OUTPUT") == "1":
        print("mock runner intentionally produced no output")
        return 0

    parameters = json.loads((BASE_DIR / "parameters.json").read_text(encoding="utf-8"))
    template = json.loads((BASE_DIR / ".mock_metrics_template.json").read_text(encoding="utf-8"))
    design = {name: parse_value(parameters[name]) for name in ("Ib", "Cc", "Rz")}
    template["design_variables"] = design
    template["circuit"] = "TC2_stage"
    template["mock_run"] = True
    template["runner_finished_at"] = now()
    (BASE_DIR / "metrics.json").write_text(
        json.dumps(template, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )

    manifest = {
        "status": "success",
        "started_at": now(),
        "finished_at": now(),
        "requested_parameters": design,
        "simulated_parameters": design,
        "parameter_consistency": {"status": "success"},
        "result_freshness": {"status": "success"},
        "steps": {
            "update_params": {"status": "success", "return_code": 0},
            "simulation": {"status": "success", "return_code": 0},
            "extract_metrics": {"status": "success", "return_code": 0},
        },
        "mock": True,
    }
    (BASE_DIR / "run_manifest.json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    print("mock runner wrote fresh metrics.json and run_manifest.json")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())