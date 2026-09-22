#!/usr/bin/env python3
"""
TC2_stage single-run evaluator.

Flow:
parameters.json
→ update_params.py
→ run_simulation.py
→ extract_metrics.py
→ metrics.json
→ run_manifest.json
"""

import json
import math
import os
import re
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path


BASE_DIR = Path(__file__).resolve().parent

PARAMETERS_JSON = BASE_DIR / "parameters.json"
UPDATE_SCRIPT = BASE_DIR / "update_params.py"
SIM_SCRIPT = BASE_DIR / "run_simulation.py"
EXTRACT_SCRIPT = BASE_DIR / "extract_metrics.py"

NETLIST_FILE = BASE_DIR / "netlist" / "input.scs"

PSF_DIR = BASE_DIR / "psf_python"
METRICS_JSON = BASE_DIR / "metrics.json"
MANIFEST_JSON = BASE_DIR / "run_manifest.json"

FRESH_FILES = [
    PSF_DIR / "designParamVals.info",
    PSF_DIR / "ac.ac",
    PSF_DIR / "noise.noise",
    METRICS_JSON,
]

REQUIRED_PARAMETER_KEYS = ("Ib", "Cc", "Rz")

REL_TOL = 1e-9
ABS_TOL = 1e-18


def iso_now():
    return datetime.now(timezone.utc).astimezone().isoformat(timespec="seconds")


def load_json(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path: Path, data):
    path.write_text(
        json.dumps(data, indent=2, ensure_ascii=False),
        encoding="utf-8",
    )


def parse_engineering_value(value):
    """
    Convert strings such as:
      1.2u, 3p, 650, 1e-6, 2.2k, 5meg
    into SI float values.
    """
    if isinstance(value, (int, float)):
        return float(value)

    text = str(value).strip().lower()

    match = re.fullmatch(
        r"([+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?)\s*([a-z]*)",
        text,
    )
    if not match:
        raise ValueError(f"无法解析工程单位数值：{value}")

    number = float(match.group(1))
    suffix = match.group(2)

    scale = {
        "": 1.0,
        "p": 1e-12,
        "n": 1e-9,
        "u": 1e-6,
        "m": 1e-3,
        "k": 1e3,
        "meg": 1e6,
    }

    if suffix not in scale:
        raise ValueError(f"暂不支持的工程单位：{suffix}")

    return number * scale[suffix]


def validate_requested_parameters(raw_params):
    missing = [k for k in REQUIRED_PARAMETER_KEYS if k not in raw_params]
    if missing:
        raise KeyError(f"parameters.json 缺少字段：{missing}")

    return {
        key: parse_engineering_value(raw_params[key])
        for key in REQUIRED_PARAMETER_KEYS
    }


def run_step(step_name, script_path, index, total):
    print(f"[{index}/{total}] {step_name}...")

    started_at = iso_now()
    t0 = time.time()

    result = subprocess.run(
        [sys.executable, str(script_path)],
        cwd=BASE_DIR,
    )

    duration = time.time() - t0
    finished_at = iso_now()

    status = "success" if result.returncode == 0 else "failed"

    if status == "success":
        print(f"[{index}/{total}] {step_name}... OK ({duration:.3f}s)")
    else:
        print(
            f"[{index}/{total}] {step_name}... "
            f"FAILED (exit {result.returncode})"
        )

    return {
        "status": status,
        "started_at": started_at,
        "finished_at": finished_at,
        "duration_s": round(duration, 6),
        "return_code": result.returncode,
    }


def mark_not_run():
    return {
        "status": "not_run",
        "started_at": None,
        "finished_at": None,
        "duration_s": 0.0,
        "return_code": None,
    }


def check_parameter_consistency(requested, simulated):
    detail = {}
    all_ok = True

    for key in REQUIRED_PARAMETER_KEYS:
        if key not in simulated:
            detail[key] = {
                "requested": requested[key],
                "simulated": None,
                "match": False,
            }
            all_ok = False
            continue

        sim_value = float(simulated[key])
        ok = math.isclose(
            requested[key],
            sim_value,
            rel_tol=REL_TOL,
            abs_tol=ABS_TOL,
        )

        detail[key] = {
            "requested": requested[key],
            "simulated": sim_value,
            "match": ok,
        }

        all_ok = all_ok and ok

    return {
        "status": "success" if all_ok else "failed",
        "detail": detail,
    }


def check_result_freshness(run_start_epoch):
    detail = {}
    all_ok = True

    # Small tolerance for filesystem timestamp precision.
    tolerance_s = 1.0

    for path in FRESH_FILES:
        exists = path.exists()

        if exists:
            mtime = path.stat().st_mtime
            fresh = mtime >= run_start_epoch - tolerance_s
            mtime_iso = datetime.fromtimestamp(
                mtime, tz=timezone.utc
            ).astimezone().isoformat(timespec="seconds")
        else:
            fresh = False
            mtime_iso = None

        detail[str(path.relative_to(BASE_DIR))] = {
            "exists": exists,
            "mtime": mtime_iso,
            "fresh": fresh,
        }

        all_ok = all_ok and fresh

    return {
        "status": "success" if all_ok else "failed",
        "detail": detail,
    }


def build_initial_manifest(started_at):
    return {
        "status": "running",
        "started_at": started_at,
        "finished_at": None,
        "duration_s": None,
        "requested_parameters": {},
        "simulated_parameters": {},
        "metrics": {},
        "steps": {
            "update_params": mark_not_run(),
            "simulation": mark_not_run(),
            "extract_metrics": mark_not_run(),
        },
        "parameter_consistency": {
            "status": "not_run",
            "detail": {},
        },
        "result_freshness": {
            "status": "not_run",
            "detail": {},
        },
    }


def fail_and_exit(manifest, overall_start, message, exit_code=1):
    manifest["status"] = "failed"
    manifest["finished_at"] = iso_now()
    manifest["duration_s"] = round(time.time() - overall_start, 6)
    write_json(MANIFEST_JSON, manifest)

    print(f"\n[失败] {message}")
    print(f"Manifest: {MANIFEST_JSON.name}")
    sys.exit(exit_code)


def main():
    overall_start = time.time()
    started_at = iso_now()

    manifest = build_initial_manifest(started_at)

    required_files = [
        PARAMETERS_JSON,
        UPDATE_SCRIPT,
        SIM_SCRIPT,
        EXTRACT_SCRIPT,
        NETLIST_FILE,
    ]

    missing = [str(p.relative_to(BASE_DIR)) for p in required_files if not p.exists()]
    if missing:
        fail_and_exit(
            manifest,
            overall_start,
            f"缺少必要文件：{missing}",
        )

    try:
        raw_requested = load_json(PARAMETERS_JSON)
        requested_si = validate_requested_parameters(raw_requested)
        manifest["requested_parameters"] = requested_si
    except Exception as exc:
        fail_and_exit(
            manifest,
            overall_start,
            str(exc),
        )

    # Remove stale metrics output so a failed run cannot be mistaken as success.
    if METRICS_JSON.exists():
        try:
            METRICS_JSON.unlink()
        except Exception as exc:
            fail_and_exit(
                manifest,
                overall_start,
                f"无法处理旧 metrics.json：{exc}",
            )

    total_steps = 3

    step = run_step(
        "Updating parameters",
        UPDATE_SCRIPT,
        1,
        total_steps,
    )
    manifest["steps"]["update_params"] = step

    if step["status"] != "success":
        fail_and_exit(
            manifest,
            overall_start,
            "update_params.py 执行失败",
            step["return_code"] or 1,
        )

    step = run_step(
        "Running Spectre",
        SIM_SCRIPT,
        2,
        total_steps,
    )
    manifest["steps"]["simulation"] = step

    if step["status"] != "success":
        fail_and_exit(
            manifest,
            overall_start,
            "run_simulation.py 执行失败",
            step["return_code"] or 1,
        )

    step = run_step(
        "Extracting metrics",
        EXTRACT_SCRIPT,
        3,
        total_steps,
    )
    manifest["steps"]["extract_metrics"] = step

    if step["status"] != "success":
        fail_and_exit(
            manifest,
            overall_start,
            "extract_metrics.py 执行失败",
            step["return_code"] or 1,
        )

    if not METRICS_JSON.exists():
        fail_and_exit(
            manifest,
            overall_start,
            "extract_metrics.py 返回成功，但没有生成 metrics.json",
        )

    try:
        metrics_data = load_json(METRICS_JSON)
        simulated = metrics_data.get("design_variables", {})
        metrics = metrics_data.get("metrics", {})

        manifest["simulated_parameters"] = simulated
        manifest["metrics"] = metrics
    except Exception as exc:
        fail_and_exit(
            manifest,
            overall_start,
            f"读取 metrics.json 失败：{exc}",
        )

    consistency = check_parameter_consistency(
        manifest["requested_parameters"],
        manifest["simulated_parameters"],
    )
    manifest["parameter_consistency"] = consistency

    if consistency["status"] != "success":
        fail_and_exit(
            manifest,
            overall_start,
            "请求参数与 Spectre 实际参数不一致",
        )

    freshness = check_result_freshness(overall_start)
    manifest["result_freshness"] = freshness

    if freshness["status"] != "success":
        fail_and_exit(
            manifest,
            overall_start,
            "结果时效性检查失败，可能读到了旧 PSF 或旧结果",
        )

    manifest["status"] = "success"
    manifest["finished_at"] = iso_now()
    manifest["duration_s"] = round(time.time() - overall_start, 6)

    write_json(MANIFEST_JSON, manifest)

    print()
    print("Parameter consistency: OK")
    print("Result freshness: OK")
    print()

    gain = metrics.get("gain_db_1hz")
    ugf = metrics.get("ugf_hz")
    phase = metrics.get("phase_at_ugf_deg")
    pm = metrics.get("pm_deg")
    irn = metrics.get("irn_10hz_v_sqrt_hz")

    print("=== TC2_stage Result ===")
    if gain is not None:
        print(f"Gain @ 1 Hz = {gain:.6f} dB")
    if ugf is not None:
        print(f"UGF         = {ugf:.6e} Hz")
    if phase is not None:
        print(f"Phase@UGF   = {phase:.6f} deg")
    if pm is not None:
        print(f"PM          = {pm:.6f} deg")
    if irn is not None:
        print(f"IRN @ 10 Hz = {irn:.6e} V/sqrt(Hz)")

    print()
    print("DONE")
    print(f"metrics.json      : {METRICS_JSON.name}")
    print(f"run_manifest.json : {MANIFEST_JSON.name}")


if __name__ == "__main__":
    main()
