#!/usr/bin/env python3
"""Reproduction-spec validation, AC metric extraction, and baseline comparison.

Standard-library only. The CLI intentionally fails closed: missing evidence never
falls back to a guessed or stale value.
"""
import argparse
import json
import math
import re
import shutil
import statistics
import subprocess
import sys
import time
from datetime import datetime
from pathlib import Path


SCALE = {"f": 1e-15, "p": 1e-12, "n": 1e-9, "u": 1e-6, "m": 1e-3, "k": 1e3, "meg": 1e6}
TOLERANCE_KEYS = ("gain_db", "bw_hz", "ugf_hz", "pm_deg", "noise")
REQUIRED_FIELDS = {
    "dimensions": ("W1", "W2", "L1", "L2"),
    "bias": ("Ib", "Cc", "Rz"),
    "test_conditions": ("temperature_c", "vdd_v", "input_amplitude_v", "load_capacitance_f"),
}
ALIASES = {
    "gain_db": ("low_freq_gain_db", "gain_db_1hz", "gain_db"),
    "bw_hz": ("bw_3db_hz", "bandwidth_3db_hz", "bw_hz"),
    "ugf_hz": ("ugf_hz", "ugf"),
    "pm_deg": ("pm_deg", "phase_margin_deg", "pm"),
    "noise": ("noise_v_sqrt_hz", "irn_10hz_v_sqrt_hz", "noise"),
}


STB_MEASUREMENT = "spectre_stb_loop_gain"
AC_TRANSFER_MEASUREMENT = "spectre_ac_voltage_transfer"
STB_METRIC_FIELDS = {
    "gain_db": "loop_gain_db_1hz",
    "bw_hz": "loop_bw_3db_hz",
    "ugf_hz": "loop_ugf_hz",
    "pm_deg": "pm_deg",
    "noise": "irn_10hz_v_sqrt_hz",
}


MILLER_DIMENSIONS = tuple(
    prefix + instance
    for instance in ("8", "9", "10", "11", "12", "13", "14", "15")
    for prefix in ("W", "L")
)


def required_fields(spec):
    if spec.get("case_id") == "diode_load_cs_4_3_1":
        return {
            **REQUIRED_FIELDS,
            "dimensions": ("W0", "L0", "W1", "L1"),
            "bias": ("vin_dc_v",),
        }
    if spec.get("case_id") == "miller_4_3_2":
        return {**REQUIRED_FIELDS, "dimensions": MILLER_DIMENSIONS}
    return REQUIRED_FIELDS


def comparison_keys(spec):
    if spec.get("measurement", {}).get("mode") == AC_TRANSFER_MEASUREMENT:
        return ("gain_db",)
    return TOLERANCE_KEYS


def sweep_analyses(spec):
    if spec.get("measurement", {}).get("mode") == AC_TRANSFER_MEASUREMENT:
        return ("ac",)
    if spec.get("measurement", {}).get("mode") == STB_MEASUREMENT:
        return ("stb", "noise")
    return ("ac", "noise")


def fixed_stb_netlist(spec):
    return (spec.get("case_id") == "miller_4_3_2"
            and sweep_analyses(spec)[0] == "stb"
            and spec.get("execution", {}).get("fixed_netlist") is True)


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


def normalize_unit(unit):
    if not isinstance(unit, str):
        raise ValueError("unit must be a string")
    raw = unit.strip().replace("µ", "u").replace("μ", "u").replace("Ω", "ohm").replace("°C", "degC")
    u = raw.lower()
    if u in ("degc", "c"):
        return 1.0, "degC", "temperature"
    if u in ("m",):
        return 1.0, "m", "length"
    if u in ("um", "nm", "mm"):
        return {"um": 1e-6, "nm": 1e-9, "mm": 1e-3}[u], "m", "length"
    if u in ("a", "ua", "na", "ma"):
        return {"a": 1.0, "ua": 1e-6, "na": 1e-9, "ma": 1e-3}[u], "A", "current"
    if u in ("f", "uf", "pf", "nf"):
        return {"f": 1.0, "uf": 1e-6, "pf": 1e-12, "nf": 1e-9}[u], "F", "capacitance"
    if u in ("ohm", "kohm", "megohm"):
        return {"ohm": 1.0, "kohm": 1e3, "megohm": 1e6}[u], "ohm", "resistance"
    if u in ("v", "uv", "mv"):
        return {"v": 1.0, "uv": 1e-6, "mv": 1e-3}[u], "V", "voltage"
    if u in ("hz", "khz", "mhz", "ghz"):
        return {"hz": 1.0, "khz": 1e3, "mhz": 1e6, "ghz": 1e9}[u], "Hz", "frequency"
    noise = re.fullmatch(r"([fpnum]?)v/(?:sqrt\(hz\)|√hz)", u)
    if noise:
        prefix = noise.group(1)
        factor = {"": 1.0, "f": 1e-15, "p": 1e-12, "n": 1e-9, "u": 1e-6, "m": 1e-3}[prefix]
        return factor, "V/sqrt(Hz)", "noise"
    raise ValueError("unsupported unit: %s" % unit)


def normalize_quantity(value, unit):
    magnitude = number(value)
    factor, normalized_unit, family = normalize_unit(unit)
    return magnitude * factor, normalized_unit, family


def validate_spec(spec, regression_mode=False):
    missing, unconfirmed, invalid, warnings = [], [], [], []
    normalized = {"dimensions": {}, "bias": {}, "test_conditions": {}}

    for section, fields in required_fields(spec).items():
        values = spec.get(section)
        if not isinstance(values, dict):
            missing.append(section)
            continue
        for field in fields:
            if field not in values:
                missing.append("%s.%s" % (section, field))
                continue
            item = values[field]
            if not isinstance(item, dict):
                missing.append("%s.%s" % (section, field))
                continue
            for key in ("value", "unit", "confirmed"):
                if key not in item:
                    missing.append("%s.%s.%s" % (section, field, key))
            if item.get("confirmed") is not True:
                unconfirmed.append("%s.%s.confirmed" % (section, field))
            if "value" in item and "unit" in item:
                try:
                    value_si, unit_si, family = normalize_quantity(item["value"], item["unit"])
                    normalized[section][field] = {"value_si": value_si, "unit_si": unit_si, "family": family}
                    expected = "length" if section == "dimensions" else {
                        "Ib": "current", "Cc": "capacitance", "Rz": "resistance",
                        "temperature_c": "temperature", "vdd_v": "voltage",
                        "input_amplitude_v": "voltage", "load_capacitance_f": "capacitance",
                    }.get(field)
                    if expected and family != expected:
                        invalid.append("%s.%s: expected %s, got %s" % (section, field, expected, family))
                except ValueError as exc:
                    invalid.append("%s.%s: %s" % (section, field, exc))

    model_value = spec.get("model")
    model = model_value if isinstance(model_value, dict) else {}
    if not isinstance(model_value, dict):
        missing.append("model")
    for key in ("name", "corner"):
        if not model.get(key):
            missing.append("model.%s" % key)
    if model.get("confirmed") is not True:
        unconfirmed.append("model.confirmed")

    measurement = spec.get("measurement")
    if not isinstance(measurement, dict):
        missing.append("measurement")
    else:
        for key in ("differential", "normalization", "phase_unwrap", "noise_unit"):
            if key not in measurement:
                missing.append("measurement.%s" % key)
        if measurement.get("noise_unit"):
            try:
                normalize_quantity(1.0, measurement["noise_unit"])
            except ValueError as exc:
                invalid.append("measurement.noise_unit: %s" % exc)

    tolerance = spec.get("tolerance")
    if not isinstance(tolerance, dict):
        missing.append("tolerance")
    else:
        for key in comparison_keys(spec):
            if key not in tolerance:
                missing.append("tolerance.%s" % key)

    sweep = spec.get("sweep")
    if not isinstance(sweep, dict):
        missing.append("sweep")
    else:
        for analysis in sweep_analyses(spec):
            item = sweep.get(analysis)
            if not isinstance(item, dict):
                missing.append("sweep.%s" % analysis)
                continue
            sweep_keys = ("start_hz", "stop_hz")
            if not fixed_stb_netlist(spec):
                sweep_keys += ("points_per_decade",)
            for key in sweep_keys:
                if key not in item:
                    missing.append("sweep.%s.%s" % (analysis, key))
                else:
                    try:
                        v = number(item[key])
                        if v <= 0 or (key == "points_per_decade" and v <= 0):
                            invalid.append("sweep.%s.%s must be positive" % (analysis, key))
                    except ValueError as exc:
                        invalid.append("sweep.%s.%s: %s" % (analysis, key, exc))
            if item.get("confirmed") is not True:
                unconfirmed.append("sweep.%s.confirmed" % analysis)

    if spec.get("baseline_suitability_confirmed") is not True:
        if regression_mode:
            warnings.append("baseline_suitability_confirmed=false: regression workflow only")
        else:
            unconfirmed.append("baseline_suitability_confirmed")

    execution = spec.get("execution")
    if isinstance(execution, dict):
        if execution.get("require_netlist_parameters") and execution.get("mapping_confirmed") is not True:
            unconfirmed.append("execution.mapping_confirmed")
        if not execution.get("bias_map"):
            missing.append("execution.bias_map")
        if not (fixed_stb_netlist(spec) or execution.get("element_map") or execution.get("netlist_parameter_map")):
            missing.append("execution.element_map")
        if not fixed_stb_netlist(spec) and not execution.get("sweep_map"):
            missing.append("execution.sweep_map")

    return {
        "status": "needs_review" if missing or unconfirmed or invalid else "ok",
        "missing": sorted(set(missing)),
        "unconfirmed": sorted(set(unconfirmed)),
        "invalid": sorted(set(invalid)),
        "warnings": sorted(set(warnings)),
        "normalized": normalized,
    }



def _points(data):
    containers = [data]
    if isinstance(data, dict) and isinstance(data.get("metrics"), dict):
        containers.append(data["metrics"])
    for key in ("ac", "ac_response", "frequency_response"):
        raw = next((container.get(key) for container in containers if isinstance(container.get(key), list)), None)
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



def _noise_points(data):
    raw = data.get("noise") if isinstance(data, dict) else None
    if not isinstance(raw, list):
        return []
    points = []
    for row in raw:
        if not isinstance(row, dict):
            continue
        freq = row.get("freq_hz", row.get("frequency_hz", row.get("freq")))
        value = row.get("noise_v_sqrt_hz", row.get("value"))
        if freq is not None and value is not None:
            points.append((number(freq), number(value)))
    return sorted(points)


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
        return {"status": "unmeasurable", "reasons": ["缺少规范化 AC 曲线，无法提取平台、BW、UGF 或 PM"]}

    normalization_applied = False
    normalization_input_amplitude_v = None
    if spec.get("measurement", {}).get("normalization") == "per_input_volt" and not data.get("ac_already_normalized", False):
        item = spec.get("test_conditions", {}).get("input_amplitude_v", {})
        if isinstance(item, dict) and item.get("value") is not None and item.get("unit"):
            try:
                input_amp = normalize_quantity(item["value"], item["unit"])[0]
                if input_amp <= 0:
                    return {"status": "unmeasurable", "reasons": ["输入幅度必须大于 0"]}
                points = [(f, g - 20.0 * math.log10(input_amp), p) for f, g, p in points]
                normalization_applied = True
                normalization_input_amplitude_v = input_amp
            except ValueError as exc:
                return {"status": "unmeasurable", "reasons": ["无法完成差模归一化: %s" % exc]}

    if spec.get("measurement", {}).get("phase_unwrap", False):
        phases = unwrap_phase([p[2] for p in points if p[2] is not None])
    else:
        phases = [p[2] for p in points if p[2] is not None]
    if phases and len(phases) != len(points):
        reasons.append("部分频点缺少相位，PM 可能不可测")

    plateau_limit_hz = spec.get("measurement", {}).get("plateau_search_max_hz", 10.0)
    plateau_tol_db = spec.get("measurement", {}).get("plateau_max_dev_db", 0.5)
    low_points = [p for p in points if p[0] <= plateau_limit_hz]
    best_window = None
    min_points = min(3, len(low_points))
    for start in range(len(low_points)):
        for end in range(start + min_points - 1, len(low_points)):
            values = [p[1] for p in low_points[start:end + 1]]
            span = max(values) - min(values)
            if span <= plateau_tol_db:
                candidate = (end - start + 1, -low_points[start][0], start, end)
                if best_window is None or candidate > best_window:
                    best_window = candidate
            elif end > start + min_points - 1:
                break
    if best_window is None:
        return {"status": "unmeasurable", "reasons": ["没有可确认的低频平台"]}

    _, _, plateau_start_idx, plateau_end_idx = best_window
    plateau_points = low_points[plateau_start_idx:plateau_end_idx + 1]
    plateau_values = [p[1] for p in plateau_points]
    plateau_gain = statistics.median(plateau_values)
    gain_points = [(p[0], p[1]) for p in points]
    bw = _cross(gain_points, plateau_gain - 3.0, plateau_end_idx)
    ugf = _cross(gain_points, 0.0, 0)
    if bw is None:
        reasons.append("未找到低于平台 3 dB 的交点")
    if ugf is None:
        reasons.append("未找到 0 dB 交点")

    phase_at_ugf = None
    if ugf is not None and len(phases) == len(points):
        phase_points = [(points[i][0], phases[i]) for i in range(len(points))]
        phase_at_ugf = _interp_log(phase_points, ugf)
    if phase_at_ugf is None:
        reasons.append("无法从同一 AC 曲线得到 UGF 处相位")

    pm = 180.0 + phase_at_ugf if phase_at_ugf is not None else None

    noise = raw.get("noise_v_sqrt_hz", raw.get("irn_10hz_v_sqrt_hz"))
    noise_unit = raw.get("noise_unit", spec.get("measurement", {}).get("noise_unit"))
    noise_points = _noise_points(data)
    if noise is None and noise_points:
        noise = _interp_log(noise_points, 10.0)
    if noise is None:
        reasons.append("缺少噪声指标")
    elif unit_family(noise_unit) != "noise":
        reasons.append("噪声单位不是 V/sqrt(Hz)")
    else:
        try:
            noise, noise_unit = normalize_quantity(noise, noise_unit)[:2]
        except ValueError as exc:
            reasons.append("噪声单位无法转换: %s" % exc)
            noise = None

    if bw is None or ugf is None or phase_at_ugf is None or pm is None or noise is None:
        return {"status": "unmeasurable", "reasons": reasons, "low_freq_gain_db": plateau_gain, "plateau_start_hz": plateau_points[0][0], "plateau_end_hz": plateau_points[-1][0], "plateau_points": len(plateau_points), "bw_3db_hz": bw, "ugf_hz": ugf, "phase_at_ugf_deg": phase_at_ugf, "pm_deg": pm, "noise_v_sqrt_hz": noise}

    return {
        "status": "ok",
        "reasons": reasons,
        "low_freq_gain_db": plateau_gain,
        "plateau_start_hz": plateau_points[0][0],
        "plateau_end_hz": plateau_points[-1][0],
        "plateau_points": len(plateau_points),
        "bw_3db_hz": bw,
        "ugf_hz": ugf,
        "phase_at_ugf_deg": phase_at_ugf,
        "pm_deg": pm,
        "noise_v_sqrt_hz": number(noise),
        "noise_unit": noise_unit,
        "phase_unwrapped": bool(spec.get("measurement", {}).get("phase_unwrap", False)),
        "differential": bool(spec.get("measurement", {}).get("differential", False)),
        "normalization": spec.get("measurement", {}).get("normalization"),
        "normalization_applied": normalization_applied,
        "normalization_input_amplitude_v": normalization_input_amplitude_v,
        "phase_source": "ac_curve",
        "pm_source": "ac_curve",
        "ugf_source": "ac_curve",
    }


def extract_ac_voltage_transfer(data):
    for freq, gain, phase in _points(data):
        if not math.isclose(freq, 1.0, rel_tol=1e-9, abs_tol=0.0):
            continue
        if gain is not None and phase is not None and all(
            math.isfinite(value) for value in (gain, phase)
        ):
            return {
                "status": "ok",
                "measurement": AC_TRANSFER_MEASUREMENT,
                "gain_db_1hz": gain,
                "phase_deg_1hz": phase,
                "phase_error_from_inversion_deg": abs((phase % 360.0) - 180.0),
            }
    return {
        "status": "unmeasurable",
        "measurement": AC_TRANSFER_MEASUREMENT,
        "reasons": ["AC transfer requires a finite gain and phase sample at 1 Hz"],
    }


def validate_stb_metrics(document):
    if document.get("measurement") != STB_MEASUREMENT:
        raise ValueError("runner metrics are missing the STB measurement identifier")
    metrics = document["metrics"]
    result = {field: number(metrics[field]) for field in STB_METRIC_FIELDS.values()}
    if not all(math.isfinite(value) for value in result.values()):
        raise ValueError("STB metrics must be finite")
    return result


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
    stb = spec.get("measurement", {}).get("mode") == STB_MEASUREMENT
    if stb and any(doc.get("measurement") != STB_MEASUREMENT for doc in (baseline, candidate)):
        raise ValueError("STB baseline and candidate must both identify the STB loop measurement")
    ac_transfer = spec.get("measurement", {}).get("mode") == AC_TRANSFER_MEASUREMENT
    if ac_transfer and any(
        doc.get("measurement") != AC_TRANSFER_MEASUREMENT for doc in (baseline, candidate)
    ):
        raise ValueError("baseline and candidate must identify the AC voltage transfer measurement")
    for key in comparison_keys(spec):
        if stb:
            name = STB_METRIC_FIELDS[key]
            base = baseline.get("metrics", {}).get(name)
            new = candidate.get("metrics", {}).get(name)
        else:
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

def apply_execution_spec(spec, workdir):
    execution = spec.get("execution", {})
    if isinstance(execution, dict) and fixed_stb_netlist(spec):
        return {"applied": False, "reason": "confirmed fixed netlist validated by builder"}
    if not isinstance(execution, dict) or not execution:
        return {"applied": False, "reason": "no execution section"}
    if execution.get("require_netlist_parameters") and execution.get("mapping_confirmed") is not True:
        raise ValueError("netlist parameter mapping is not confirmed")
    bias_map = execution.get("bias_map", {})
    parameters = {}
    validation = validate_spec(spec)
    normalized_bias = validation.get("normalized", {}).get("bias", {})
    normalized_test_conditions = validation.get("normalized", {}).get("test_conditions", {})
    for spec_name, net_name in bias_map.items():
        item = spec.get("bias", {}).get(spec_name)
        if not isinstance(item, dict) or item.get("confirmed") is not True:
            raise ValueError("bias %s is not confirmed" % spec_name)
        parameters[net_name] = "{:.12g}".format(normalized_bias[spec_name]["value_si"])
    if parameters:
        write_json(workdir / "parameters.json", parameters)

    netlist_required = execution.get("require_netlist_parameters", False)
    netlist_name = execution.get("netlist")
    netlist_patched = []
    if netlist_name:
        netlist_path = workdir / netlist_name
        if not netlist_path.is_file():
            if netlist_required:
                raise ValueError("netlist not found: %s" % netlist_path)
        else:
            text = netlist_path.read_text(encoding="utf-8", errors="replace")
            mapping = execution.get("netlist_parameter_map", {})
            for spec_name, net_name in mapping.items():
                item = spec.get("test_conditions", {}).get(spec_name)
                if not isinstance(item, dict) or item.get("value") is None:
                    if netlist_required:
                        raise ValueError("test condition %s has no value" % spec_name)
                    continue
                if item.get("confirmed") is not True and netlist_required:
                    raise ValueError("test condition %s is not confirmed" % spec_name)
                pattern = re.compile(r"(?<![A-Za-z0-9_])(" + re.escape(net_name) + r"\s*=\s*)([^\s\\]+)")
                if not pattern.search(text):
                    raise ValueError("netlist parameter %s not found" % net_name)
                normalized = normalized_test_conditions.get(spec_name)
                if not normalized:
                    raise ValueError("test condition %s has no normalized value" % spec_name)
                value = "{:.12g}".format(normalized["value_si"])
                text = pattern.sub(lambda m: m.group(1) + value, text)
                netlist_patched.append(net_name)

            for spec_name, element in execution.get("element_map", {}).items():
                item = spec.get("test_conditions", {}).get(spec_name)
                instance = element.get("instance") if isinstance(element, dict) else None
                parameter = element.get("parameter") if isinstance(element, dict) else None
                if not item or not instance or not parameter:
                    if netlist_required:
                        raise ValueError("invalid element mapping for %s" % spec_name)
                    continue
                if item.get("value") is None or (netlist_required and item.get("confirmed") is not True):
                    raise ValueError("test condition %s is not confirmed" % spec_name)
                pattern = re.compile(
                    r"^([ \t]*" + re.escape(instance) + r"\b[^\n]*?\b" + re.escape(parameter) + r"\s*=\s*)([^\s]+)",
                    re.MULTILINE,
                )
                if not pattern.search(text):
                    raise ValueError("netlist element %s.%s not found" % (instance, parameter))
                normalized = normalized_test_conditions.get(spec_name)
                if not normalized:
                    raise ValueError("test condition %s has no normalized value" % spec_name)
                value = "{:.12g}".format(normalized["value_si"])
                text = pattern.sub(lambda m: m.group(1) + value, text)
                netlist_patched.append("%s.%s" % (instance, parameter))

            sweep_map = execution.get("sweep_map", {})
            for analysis, mapping_item in sweep_map.items():
                item = spec.get("sweep", {}).get(analysis)
                if not isinstance(item, dict):
                    if netlist_required:
                        raise ValueError("sweep %s missing" % analysis)
                    continue
                keyword = mapping_item.get("keyword", analysis)
                for spec_key, net_key in (("start_hz", "start"), ("stop_hz", "stop"), ("points_per_decade", "dec")):
                    if item.get("confirmed") is not True and netlist_required:
                        raise ValueError("sweep %s is not confirmed" % analysis)
                    value = item.get(spec_key)
                    pattern = re.compile(
                        r"^([ \t]*" + re.escape(keyword) + r"\b[^\n]*?\b" + net_key + r"\s*=\s*)([^\s]+)",
                        re.MULTILINE,
                    )
                    if not pattern.search(text):
                        raise ValueError("testbench sweep %s.%s not found" % (keyword, net_key))
                    text = pattern.sub(lambda m: m.group(1) + str(value), text)
                    netlist_patched.append("%s.%s" % (keyword, net_key))
            netlist_path.write_text(text, encoding="utf-8")

    runtime = {
        "normalized": validate_spec(spec).get("normalized", {}),
        "bias_parameters_written": parameters,
        "netlist_patched": netlist_patched,
    }
    write_json(workdir / "repro_runtime_spec.json", runtime)
    return {"applied": True, **runtime}


def backup_old_outputs(workdir):
    names = ("metrics.json", "run_manifest.json")
    existing = [workdir / name for name in names if (workdir / name).exists()]
    if not existing:
        return None, []
    stamp = datetime.now().strftime("%Y%m%dT%H%M%S%f")
    backup = workdir / ".repro_tool_backups" / stamp
    backup.mkdir(parents=True, exist_ok=True)
    moved = []
    for path in existing:
        shutil.move(str(path), str(backup / path.name))
        moved.append(str(backup / path.name))
    return backup, moved


def ac_voltage_transfer_points(ac_text, input_node, output_node):
    """Read complex node voltages grouped by frequency in a PSF text export."""
    numeric = r"[Ee0-9+\-.]+"
    frequency_pattern = re.compile(r'^"freq"\s+(' + numeric + r')\s*$')
    voltage_pattern = re.compile(
        r'^"([^"]+)"\s+\(\s*(' + numeric + r')\s+(' + numeric + r')\s*\)\s*$'
    )
    samples = []
    sample = None
    nodes = (input_node, output_node)
    for line in ac_text.splitlines():
        line = line.strip()
        frequency = frequency_pattern.match(line)
        if frequency:
            sample = (float(frequency.group(1)), {})
            samples.append(sample)
            continue
        voltage = voltage_pattern.match(line)
        if sample is not None and voltage and voltage.group(1) in nodes:
            node, real, imag = voltage.groups()
            if node in sample[1]:
                raise ValueError("duplicate AC node %s at %g Hz" % (node, sample[0]))
            sample[1][node] = complex(float(real), float(imag))

    if not samples:
        raise ValueError("PSF export produced no AC frequency points")

    points = []
    for frequency, voltages in samples:
        for node in nodes:
            if node not in voltages:
                raise ValueError("AC node %s missing at %g Hz" % (node, frequency))
        vin = voltages[input_node]
        if vin == 0:
            raise ValueError("AC input %s is zero at %g Hz" % (input_node, frequency))
        transfer = voltages[output_node] / vin
        magnitude = abs(transfer)
        points.append({
            "freq_hz": frequency,
            "gain_db": 20.0 * math.log10(magnitude) if magnitude > 0 else None,
            "phase_deg": math.degrees(math.atan2(transfer.imag, transfer.real)),
        })
    return points


def export_spectre_curves(workdir, measurement=None):
    psf_dir = workdir / "psf_python"
    ac_path = psf_dir / "ac.ac"
    noise_path = psf_dir / "noise.noise"

    def psf_text(path):
        proc = subprocess.run(["psf", "-i", str(path)], capture_output=True, text=True)
        if proc.returncode != 0:
            raise ValueError("psf export failed for %s" % path)
        return proc.stdout

    measurement = measurement or {}
    if measurement.get("mode") == AC_TRANSFER_MEASUREMENT:
        input_node = measurement.get("input_node")
        output_node = measurement.get("output_node")
        if not input_node or not output_node or input_node == output_node:
            raise ValueError("AC transfer requires distinct input and output nodes")
        if not ac_path.is_file():
            raise ValueError("psf_python/ac.ac missing")
        return {
            "ac": ac_voltage_transfer_points(psf_text(ac_path), input_node, output_node),
            "ac_already_normalized": True,
        }

    if not ac_path.is_file() or not noise_path.is_file():
        raise ValueError("psf_python/ac.ac or noise.noise missing")

    ac_text = psf_text(ac_path)
    noise_text = psf_text(noise_path)
    freq = None
    ac = []
    noise = []
    freq_re = re.compile(r'^"freq"\s+([Ee0-9+\-.]+)')
    vout_re = re.compile(r'^"Vout"\s+\(\s*([Ee0-9+\-.]+)\s+([Ee0-9+\-.]+)\s*\)')
    in_re = re.compile(r'^"in"\s+([Ee0-9+\-.]+)')
    for line in ac_text.splitlines():
        line = line.strip()
        m = freq_re.match(line)
        if m:
            freq = float(m.group(1))
            continue
        m = vout_re.match(line)
        if m and freq is not None:
            re_part, im_part = float(m.group(1)), float(m.group(2))
            magnitude = math.hypot(re_part, im_part)
            ac.append({"freq_hz": freq, "gain_db": 20.0 * math.log10(magnitude) if magnitude > 0 else None, "phase_deg": math.degrees(math.atan2(im_part, re_part))})
    freq = None
    for line in noise_text.splitlines():
        line = line.strip()
        m = freq_re.match(line)
        if m:
            freq = float(m.group(1))
            continue
        m = in_re.match(line)
        if m and freq is not None:
            noise.append({"freq_hz": freq, "noise_v_sqrt_hz": float(m.group(1))})
    if not ac or not noise:
        raise ValueError("PSF export produced no AC or noise points")
    return {"ac": ac, "noise": noise, "noise_unit": "V/sqrt(Hz)", "ac_already_normalized": False}



def get_path(document, path):
    value = document
    for part in path.split("."):
        if not isinstance(value, dict) or part not in value:
            raise KeyError(path)
        value = value[part]
    return value


def set_path(document, path, value):
    parts = path.split(".")
    current = document
    for part in parts[:-1]:
        current = current.setdefault(part, {})
    current[parts[-1]] = value


def convert_spec(source, mapping):
    fields = mapping.get("fields", mapping) if isinstance(mapping, dict) else {}
    output = json.loads(json.dumps(mapping.get("defaults", {}), ensure_ascii=False)) if isinstance(mapping, dict) else {}
    missing = []
    for target, source_path in fields.items():
        try:
            set_path(output, target, get_path(source, source_path))
        except KeyError:
            missing.append(source_path)
    return output, {"missing": sorted(set(missing))}



def run_spec(spec_path, runner, workdir, baseline=None, regression_mode=False):
    spec = load_json(spec_path)
    validation = validate_spec(spec, regression_mode=regression_mode)
    if validation["status"] != "ok":
        return 2, {"status": "needs_review", "validation": validation}
    workdir = Path(workdir).resolve()
    if not workdir.is_dir():
        return 3, {"status": "failed", "error": "workdir not found"}
    try:
        execution_context = apply_execution_spec(spec, workdir)
    except ValueError as exc:
        return 2, {"status": "needs_review", "error": str(exc)}
    backup, moved = backup_old_outputs(workdir)
    start_epoch = time.time()
    result = subprocess.run([sys.executable, str(Path(runner).resolve())], cwd=str(workdir), capture_output=True, text=True)
    if result.returncode != 0:
        return 3, {"status": "failed", "return_code": result.returncode, "stdout": result.stdout, "stderr": result.stderr, "stale_outputs_backup": str(backup) if backup else None}
    metrics_path = workdir / "metrics.json"
    manifest_path = workdir / "run_manifest.json"
    if not metrics_path.is_file() or not manifest_path.is_file():
        return 3, {"status": "failed", "error": "runner did not create new metrics.json and run_manifest.json", "stale_outputs_backup": str(backup) if backup else None}
    if min(metrics_path.stat().st_mtime, manifest_path.stat().st_mtime) < start_epoch - 1:
        return 3, {"status": "failed", "error": "result files are stale", "stale_outputs_backup": str(backup) if backup else None}
    manifest = load_json(manifest_path)
    if manifest.get("status") != "success":
        return 3, {"status": "failed", "error": "manifest status is not success", "manifest": manifest}
    for key in ("parameter_consistency", "result_freshness"):
        if key in manifest and manifest[key].get("status") != "success":
            return 3, {"status": "failed", "error": "manifest %s is not success" % key, "manifest": manifest}
    metrics_doc = load_json(metrics_path)
    bias_map = spec.get("execution", {}).get("bias_map", {})
    normalized_bias = validation.get("normalized", {}).get("bias", {})
    for spec_name, net_name in bias_map.items():
        expected = normalized_bias[spec_name]["value_si"]
        for source_name, source in (("requested_parameters", manifest.get("requested_parameters", {})), ("simulated_parameters", manifest.get("simulated_parameters", {}))):
            actual = source.get(net_name)
            if actual is None or not math.isclose(float(actual), expected, rel_tol=1e-6, abs_tol=1e-18):
                return 3, {"status": "failed", "error": "manifest %s.%s does not match spec" % (source_name, net_name), "manifest": manifest}
    design = metrics_doc.get("design_variables", {})
    for spec_name, net_name in bias_map.items():
        expected = normalized_bias[spec_name]["value_si"]
        actual = design.get(net_name)
        if actual is None or not math.isclose(float(actual), expected, rel_tol=1e-6, abs_tol=1e-18):
            return 3, {"status": "failed", "error": "metrics.design_variables.%s does not match spec" % net_name, "metrics": metrics_doc}
    measurement = spec.get("measurement", {})
    if measurement.get("mode") == AC_TRANSFER_MEASUREMENT:
        try:
            freshness = manifest.get("result_freshness")
            directory = freshness.get("directory") if isinstance(freshness, dict) else None
            if (not isinstance(directory, str)
                    or not re.fullmatch(r"spectre-run\.[A-Za-z0-9_-]+", directory)):
                raise ValueError("AC transfer requires a per-run PSF directory in the manifest")
            result_dir = workdir / directory
            ac_path = result_dir / "psf_python" / "ac.ac"
            if (not result_dir.is_dir() or not ac_path.is_file()
                    or workdir.resolve() not in result_dir.resolve().parents
                    or result_dir.resolve() not in ac_path.resolve().parents):
                raise ValueError("AC transfer PSF is missing or outside the current run directory")
            if ac_path.stat().st_mtime < start_epoch - 1:
                raise ValueError("AC transfer PSF predates the current run")
            curves = export_spectre_curves(result_dir, measurement)
        except ValueError as exc:
            return 3, {"status": "unmeasurable", "error": str(exc)}
        extracted = extract_ac_voltage_transfer(curves)
        if extracted["status"] != "ok":
            return 3, extracted
    elif measurement.get("mode") == STB_MEASUREMENT:
        try:
            values = validate_stb_metrics(metrics_doc)
        except (KeyError, TypeError, ValueError) as exc:
            return 3, {"status": "unmeasurable", "error": str(exc)}
        extracted = {
            "status": "ok",
            "measurement": STB_MEASUREMENT,
            "metrics": values,
            "low_freq_gain_db": values["loop_gain_db_1hz"],
            "bw_3db_hz": values["loop_bw_3db_hz"],
            "ugf_hz": values["loop_ugf_hz"],
            "pm_deg": values["pm_deg"],
            "noise_v_sqrt_hz": values["irn_10hz_v_sqrt_hz"],
        }
    else:
        data = metrics_doc
        require_psf = spec.get("execution", {}).get("require_psf_curves", False)
        if require_psf and len(_points(metrics_doc)) < 2:
            try:
                data = dict(metrics_doc)
                data.update(export_spectre_curves(workdir))
            except ValueError as exc:
                return 3, {"status": "unmeasurable", "error": str(exc), "stale_outputs_backup": str(backup) if backup else None}
        extracted = extract_metrics(data, spec)
    output = {"status": extracted["status"], "workflow_mode": "regression" if regression_mode else "standard", "design_suitability_status": "needs_review" if regression_mode else "not_marked", "metrics": extracted, "runner_return_code": result.returncode, "execution": execution_context, "manifest": manifest, "stale_outputs_backup": str(backup) if backup else None}
    if baseline:
        try:
            output["comparison"] = compare_metrics(spec, load_json(baseline), extracted)
        except ValueError as exc:
            return 3, {**output, "status": "failed", "error": str(exc)}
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

    p = sub.add_parser("export")
    p.add_argument("--workdir", required=True)
    p.add_argument("--output", required=True)

    p = sub.add_parser("convert")
    p.add_argument("--input", required=True)
    p.add_argument("--mapping", required=True)
    p.add_argument("--output", required=True)
    p.add_argument("--report")

    p = sub.add_parser("run")
    p.add_argument("--spec", required=True)
    p.add_argument("--runner", required=True)
    p.add_argument("--workdir", required=True)
    p.add_argument("--baseline")
    p.add_argument("--output")
    p.add_argument("--report")
    p.add_argument("--regression-mode", action="store_true")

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
    elif args.command == "export":
        try:
            report = export_spectre_curves(Path(args.workdir).resolve())
            write_json(args.output, report)
            status = 0
        except ValueError as exc:
            report = {"status": "unmeasurable", "error": str(exc)}
            status = 3
    elif args.command == "convert":
        converted, conversion = convert_spec(load_json(args.input), load_json(args.mapping))
        validation = validate_spec(converted)
        report = {"status": validation["status"], "conversion": conversion, "validation": validation}
        write_json(args.output, converted)
        if args.report:
            write_json(args.report, report)
        status = 0 if validation["status"] == "ok" else 2
    else:
        status, report = run_spec(args.spec, args.runner, args.workdir, args.baseline, regression_mode=args.regression_mode)

    if getattr(args, "output", None) and args.command != "convert":
        write_json(args.output, report)
    if getattr(args, "report", None) and args.command == "run" and "comparison" in report:
        Path(args.report).parent.mkdir(parents=True, exist_ok=True)
        Path(args.report).write_text(comparison_markdown(report["comparison"]), encoding="utf-8")
    print(json.dumps(report, ensure_ascii=False, indent=2))
    return status


if __name__ == "__main__":
    raise SystemExit(main())


