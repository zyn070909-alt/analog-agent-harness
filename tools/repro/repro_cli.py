#!/usr/bin/env python3
"""Reproduction-spec validation, AC metric extraction, and baseline comparison.

Standard-library only. The CLI intentionally fails closed: missing evidence never
falls back to a guessed or stale value.
"""
import argparse
import json
import math
import re
import statistics
import subprocess
import sys
from pathlib import Path


SCALE = {"f": 1e-15, "p": 1e-12, "n": 1e-9, "u": 1e-6, "m": 1e-3, "k": 1e3, "meg": 1e6}
TOLERANCE_KEYS = ("gain_db", "bw_hz", "ugf_hz", "pm_deg", "noise")
ALIASES = {
    "gain_db": ("low_freq_gain_db", "gain_db_1hz", "gain_db"),
    "bw_hz": ("bw_3db_hz", "bandwidth_3db_hz", "bw_hz"),
    "ugf_hz": ("ugf_hz", "ugf"),
    "pm_deg": ("pm_deg", "phase_margin_deg", "pm"),
    "noise": ("noise_v_sqrt_hz", "irn_10hz_v_sqrt_hz", "noise"),
}


def load_json(path):
    with open(path, "r", encoding="utf-8") as stream:
        return json.load(stream)


def write_json(path, data):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def number(value):
    """Parse a number with an optional engineering suffix."""
    if isinstance(value, bool):
        raise ValueError("bool is not a number")
    if isinstance(value, (int, float)):
        value = float(value)
        if not math.isfinite(value):
            raise ValueError("non-finite number")
        return value
    if not isinstance(value, str):
        raise ValueError("expected number or numeric string")
    text = value.strip().replace("Ω", "ohm").replace("µ", "u")
    match = re.fullmatch(r"([+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?)\s*([a-zA-Z]+)?", text)
    if not match:
        raise ValueError("invalid numeric value: %r" % value)
    base = float(match.group(1))
    suffix = (match.group(2) or "").lower()
    if suffix and suffix not in SCALE:
        raise ValueError("unsupported suffix: %s" % suffix)
    return base * SCALE.get(suffix, 1.0)


def unit_family(unit):
    if not isinstance(unit, str):
        return "unknown"
    u = unit.strip().lower().replace("µ", "u").replace("μ", "u")
    u = u.replace("ω", "ohm").replace("°c", "degc")
    if u in ("m", "um", "nm", "mm"):
        return "length"
    if u in ("a", "ua", "na", "ma"):
        return "current"
    if u in ("f", "uf", "pf", "nf"):
        return "capacitance"
    if u in ("ohm", "kohm", "megohm"):
        return "resistance"
    if u in ("v", "uv", "mv"):
        return "voltage"
    if u in ("degc", "c"):
        return "temperature"
    if u in ("hz", "khz", "mhz", "ghz"):
        return "frequency"
    compact = u.replace(" ", "")
    if "v" in compact and ("sqrt(hz)" in compact or "√hz" in compact):
        return "noise"
    return "unknown"


def item_value(item):
    if isinstance(item, dict):
        if "value" not in item:
            raise ValueError("missing value")
        return number(item["value"])
    return number(item)


def validate_spec(spec):
    missing, unconfirmed, invalid = [], [], []

    required = ("model", "dimensions", "bias", "test_conditions", "tolerance")
    for name in required:
        if name not in spec or not isinstance(spec[name], dict) or not spec[name]:
            missing.append(name)
        elif name == "model" and not spec[name].get("confirmed", False):
            missing.append("model.name" if not spec[name].get("name") else "model.corner")
        elif name != "model" and not spec[name]:
            missing.append(name)

    model = spec.get("model") if isinstance(spec.get("model"), dict) else {}
    if not model.get("name"):
        missing.append("model.name")
    if not model.get("corner"):
        missing.append("model.corner")
    if "confirmed" in model and model.get("confirmed") is not True:
        unconfirmed.append("model.confirmed")

    expected = {
        "dimensions": "length",
        "bias": None,
        "test_conditions": None,
    }
    for section in ("dimensions", "bias", "test_conditions"):
        values = spec.get(section)
        if not isinstance(values, dict):
            continue
        for key, item in values.items():
            if not isinstance(item, dict):
                missing.append("%s.%s" % (section, key))
                continue
            if "value" not in item or "unit" not in item:
                missing.append("%s.%s" % (section, key))
                continue
            try:
                item_value(item)
            except ValueError as exc:
                invalid.append("%s.%s: %s" % (section, key, exc))
            if item.get("confirmed") is not True:
                unconfirmed.append("%s.%s.confirmed" % (section, key))
            family = unit_family(item.get("unit"))
            if key == "temperature_c" and family != "temperature":
                invalid.append("%s.%s unit must be temperature" % (section, key))
            elif key in ("vdd_v", "vcm_v", "input_amplitude_v") and family != "voltage":
                invalid.append("%s.%s unit must be voltage" % (section, key))
            elif key == "Ib" and family != "current":
                invalid.append("%s.%s unit must be current" % (section, key))
            elif key == "Cc" and family != "capacitance":
                invalid.append("%s.%s unit must be capacitance" % (section, key))
            elif key == "Rz" and family != "resistance":
                invalid.append("%s.%s unit must be resistance" % (section, key))
            elif section == "dimensions" and family != "length":
                invalid.append("%s.%s unit must be length" % (section, key))

    measurement = spec.get("measurement", {})
    if not isinstance(measurement, dict):
        missing.append("measurement")
    else:
        for key in ("differential", "normalization", "phase_unwrap", "noise_unit"):
            if key not in measurement:
                missing.append("measurement.%s" % key)
        if measurement.get("noise_unit") and unit_family(measurement["noise_unit"]) != "noise":
            invalid.append("measurement.noise_unit: expected V/sqrt(Hz)")

    tolerance = spec.get("tolerance", {})
    if isinstance(tolerance, dict):
        for key in ("gain_db", "bw_hz", "ugf_hz", "pm_deg", "noise"):
            if key not in tolerance:
                missing.append("tolerance.%s" % key)
    elif "tolerance" in spec:
        invalid.append("tolerance must be an object")

    return {
        "status": "needs_review" if missing or unconfirmed or invalid else "ok",
        "missing": sorted(set(missing)),
        "unconfirmed": sorted(set(unconfirmed)),
        "invalid": sorted(set(invalid)),
    }


def _points(data):
    for key in ("ac", "ac_response", "frequency_response"):
        raw = data.get(key)
        if isinstance(raw, list):
            points = []
            for row in raw:
                if isinstance(row, dict):
                    f = row.get("freq_hz", row.get("frequency_hz", row.get("freq")))
                    g = row.get("gain_db", row.get("magnitude_db"))
                    p = row.get("phase_deg", row.get("phase"))
                    if f is not None and g is not None:
                        points.append((number(f), number(g), None if p is None else number(p)))
            return sorted(points)
    return []


def unwrap_phase(values):
    result = []
    offset = 0.0
    previous = None
    for value in values:
        current = value + offset
        if previous is not None:
            while current - previous > 180.0:
                offset -= 360.0
                current -= 360.0
            while current - previous < -180.0:
                offset += 360.0
                current += 360.0
        result.append(current)
        previous = current
    return result


def _interp_log(points, target):
    if len(points) < 2:
        return None
    for index in range(len(points) - 1):
        f1, y1 = points[index]
        f2, y2 = points[index + 1]
        if f1 <= target <= f2 and f1 > 0 and f2 > 0:
            if f1 == f2:
                return y1
            t = (math.log10(target) - math.log10(f1)) / (math.log10(f2) - math.log10(f1))
            return y1 + t * (y2 - y1)
    return None


def _cross(points, level, start=0):
    for index in range(max(start, 0), len(points) - 1):
        f1, y1 = points[index]
        f2, y2 = points[index + 1]
        if (y1 - level) * (y2 - level) <= 0:
            if y1 == y2:
                return f1
            t = (level - y1) / (y2 - y1)
            if f1 > 0 and f2 > 0:
                return 10 ** (math.log10(f1) + t * (math.log10(f2) - math.log10(f1)))
            return f1 + t * (f2 - f1)
    return None


def extract_metrics(data, spec):
    raw = data.get("metrics", data) if isinstance(data, dict) else {}
    points = _points(data)
    reasons = []
    if len(points) < 2:
        return {"status": "unmeasurable", "reasons": ["AC 频率响应不足，无法提取平台、BW 或 UGF"]}

    if spec.get("measurement", {}).get("phase_unwrap", False):
        phases = unwrap_phase([p[2] for p in points if p[2] is not None])
    else:
        phases = [p[2] for p in points if p[2] is not None]
    if phases and len(phases) != len(points):
        reasons.append("部分频点缺少相位，PM 可能不可测")

    first_freq = points[0][0]
    gain_limit = first_freq * 10.0
    plateau = [p for p in points if p[0] <= gain_limit]
    plateau_values = [p[1] for p in plateau]
    if len(plateau_values) < 2 or max(plateau_values) - min(plateau_values) > spec.get("measurement", {}).get("plateau_max_dev_db", 0.5):
        return {"status": "unmeasurable", "reasons": ["没有可确认的低频平台"]}

    plateau_gain = statistics.median(plateau_values)
    gain_points = [(p[0], p[1]) for p in points]
    bw = _cross(gain_points, plateau_gain - 3.0, len(plateau) - 1)
    ugf = _cross(gain_points, 0.0, 0)
    if bw is None:
        reasons.append("未找到低于平台 3 dB 的交点")
    if ugf is None:
        reasons.append("未找到 0 dB 交点")

    phase_at_ugf = raw.get("phase_at_ugf_deg")
    if phase_at_ugf is None and ugf is not None and len(phases) == len(points):
        phase_points = [(points[i][0], phases[i]) for i in range(len(points))]
        phase_at_ugf = _interp_log(phase_points, ugf)
    if phase_at_ugf is None:
        reasons.append("无法得到 UGF 处相位")

    pm = raw.get("pm_deg")
    if pm is None and phase_at_ugf is not None:
        pm = 180.0 + phase_at_ugf

    noise = raw.get("noise_v_sqrt_hz", raw.get("irn_10hz_v_sqrt_hz"))
    noise_unit = raw.get("noise_unit", spec.get("measurement", {}).get("noise_unit"))
    if noise is None:
        reasons.append("缺少噪声指标")
    elif unit_family(noise_unit) != "noise":
        reasons.append("噪声单位不是 V/sqrt(Hz)")

    if bw is None or ugf is None or phase_at_ugf is None or pm is None or noise is None:
        return {"status": "unmeasurable", "reasons": reasons, "low_freq_gain_db": plateau_gain, "bw_3db_hz": bw, "ugf_hz": ugf, "phase_at_ugf_deg": phase_at_ugf, "pm_deg": pm, "noise_v_sqrt_hz": noise}

    return {
        "status": "ok",
        "reasons": reasons,
        "low_freq_gain_db": plateau_gain,
        "bw_3db_hz": bw,
        "ugf_hz": ugf,
        "phase_at_ugf_deg": phase_at_ugf,
        "pm_deg": pm,
        "noise_v_sqrt_hz": number(noise),
        "noise_unit": "V/sqrt(Hz)",
        "phase_unwrapped": bool(spec.get("measurement", {}).get("phase_unwrap", False)),
        "differential": bool(spec.get("measurement", {}).get("differential", False)),
        "normalization": spec.get("measurement", {}).get("normalization"),
    }


def _metric_from_doc(doc, key):
    raw = doc.get("metrics", doc) if isinstance(doc, dict) else {}
    for name in ALIASES[key]:
        if name in raw:
            return raw[name]
        if name in doc:
            return doc[name]
    return None


def compare_metrics(spec, baseline, candidate):
    tolerances = spec.get("tolerance", {})
    rows = []
    for key in TOLERANCE_KEYS:
        base = _metric_from_doc(baseline, key)
        new = _metric_from_doc(candidate, key)
        tolerance = tolerances.get(key, {})
        row = {"metric": key, "baseline": base, "candidate": new, "tolerance": tolerance}
        if base is None or new is None:
            row.update(status="FAIL", error="missing metric", abs_error=None, rel_error=None)
        else:
            try:
                b = number(base)
                n = number(new)
                abs_error = n - b
                rel_error = abs(abs_error) / abs(b) if b != 0 else (0.0 if abs_error == 0 else float("inf"))
                abs_tol = float(tolerance.get("abs", 0.0))
                rel_tol = float(tolerance.get("rel", 0.0))
                allowed = max(abs_tol, abs(b) * rel_tol) if b != 0 else abs_tol
                passed = abs(abs_error) <= allowed
                row.update(status="PASS" if passed else "FAIL", error=None, abs_error=abs_error, rel_error=rel_error, allowed_error=allowed)
            except (TypeError, ValueError) as exc:
                row.update(status="FAIL", error=str(exc), abs_error=None, rel_error=None)
        rows.append(row)
    overall = all(row["status"] == "PASS" for row in rows)
    return {"status": "PASS" if overall else "FAIL", "overall_pass": overall, "metrics": rows}


def comparison_markdown(report):
    lines = [
        "# Baseline Comparison",
        "",
        "Overall: %s" % report.get("status", "UNKNOWN"),
        "",
        "| Metric | Baseline | Candidate | Abs Error | Rel Error | Tolerance | Status |",
        "|---|---:|---:|---:|---:|---|---|",
    ]
    for row in report.get("metrics", []):
        lines.append("| %s | %s | %s | %s | %s | %s | %s |" % (
            row.get("metric"),
            row.get("baseline"),
            row.get("candidate"),
            row.get("abs_error"),
            row.get("rel_error"),
            json.dumps(row.get("tolerance", {}), ensure_ascii=False),
            row.get("status"),
        ))
    return "\n".join(lines) + "\n"

def run_spec(spec_path, runner, workdir, baseline=None):
    spec = load_json(spec_path)
    validation = validate_spec(spec)
    if validation["status"] != "ok":
        return 2, {"status": "needs_review", "validation": validation}
    workdir = Path(workdir).resolve()
    result = subprocess.run([sys.executable, str(Path(runner).resolve())], cwd=str(workdir), capture_output=True, text=True)
    if result.returncode != 0:
        return 3, {"status": "failed", "return_code": result.returncode, "stdout": result.stdout, "stderr": result.stderr}
    metrics_path = workdir / "metrics.json"
    if not metrics_path.is_file():
        return 3, {"status": "failed", "error": "runner did not create metrics.json"}
    extracted = extract_metrics(load_json(metrics_path), spec)
    output = {"status": extracted["status"], "metrics": extracted, "runner_return_code": result.returncode}
    if baseline:
        output["comparison"] = compare_metrics(spec, load_json(baseline), extracted)
    return (0 if extracted["status"] == "ok" and output.get("comparison", {}).get("overall_pass", True) else 3), output


def main(argv=None):
    parser = argparse.ArgumentParser(description="Reproduction validation and measurement tools")
    sub = parser.add_subparsers(dest="command", required=True)

    p = sub.add_parser("validate")
    p.add_argument("--spec", required=True)
    p.add_argument("--output")

    p = sub.add_parser("extract")
    p.add_argument("--spec", required=True)
    p.add_argument("--input", required=True)
    p.add_argument("--output")

    p = sub.add_parser("compare")
    p.add_argument("--spec", required=True)
    p.add_argument("--baseline", required=True)
    p.add_argument("--candidate", required=True)
    p.add_argument("--output")
    p.add_argument("--report")

    p = sub.add_parser("run")
    p.add_argument("--spec", required=True)
    p.add_argument("--runner", required=True)
    p.add_argument("--workdir", required=True)
    p.add_argument("--baseline")
    p.add_argument("--output")
    p.add_argument("--report")

    args = parser.parse_args(argv)
    if args.command == "validate":
        report = validate_spec(load_json(args.spec))
        status = 0 if report["status"] == "ok" else 2
    elif args.command == "extract":
        report = extract_metrics(load_json(args.input), load_json(args.spec))
        status = 0 if report["status"] == "ok" else 3
    elif args.command == "compare":
        report = compare_metrics(load_json(args.spec), load_json(args.baseline), load_json(args.candidate))
        status = 0 if report["overall_pass"] else 4
        if args.report:
            Path(args.report).parent.mkdir(parents=True, exist_ok=True)
            Path(args.report).write_text(comparison_markdown(report), encoding="utf-8")
    else:
        status, report = run_spec(args.spec, args.runner, args.workdir, args.baseline)

    if getattr(args, "output", None):
        write_json(args.output, report)
    if getattr(args, "report", None) and args.command == "run" and "comparison" in report:
        Path(args.report).parent.mkdir(parents=True, exist_ok=True)
        Path(args.report).write_text(comparison_markdown(report["comparison"]), encoding="utf-8")
    print(json.dumps(report, ensure_ascii=False, indent=2))
    return status


if __name__ == "__main__":
    raise SystemExit(main())


