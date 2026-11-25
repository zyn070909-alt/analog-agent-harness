"""Read Miller STB and noise results from a completed Spectre run."""
import argparse
import json
import math
import subprocess
from pathlib import Path


def values(path):
    output = subprocess.check_output(["psf", "-i", str(path)], text=True)
    lines = iter(output.splitlines())
    for line in lines:
        if line.strip() == "VALUE":
            break
    else:
        raise ValueError(f"{path.name}: missing VALUE section")
    for line in lines:
        fields = line.strip().split()
        if fields and fields[0] == "END":
            break
        if fields:
            yield fields


def trace(path, name, complex_trace=False):
    points = []
    freq = None
    for fields in values(path):
        if fields[0] == '"freq"':
            freq = float(fields[1])
        if fields[0] == name:
            if freq is None or freq <= 0 or (points and freq <= points[-1][0]):
                raise ValueError(f"{path.name}: invalid frequency ordering")
            if complex_trace:
                amplitude = math.hypot(float(fields[1].lstrip("(")), float(fields[2].rstrip(")")))
                value = 20 * math.log10(amplitude)
            else:
                value = float(fields[1])
            if not math.isfinite(value):
                raise ValueError(f"{path.name}: non-finite {name}")
            points.append((freq, value))
    return points


def sample(points, frequency):
    for (f1, v1), (f2, v2) in zip(points, points[1:]):
        if f1 <= frequency <= f2:
            fraction = math.log(frequency / f1) / math.log(f2 / f1)
            return v1 + fraction * (v2 - v1)
    raise ValueError(f"sweep does not cover {frequency:g} Hz")


def bandwidth(points, target):
    for (f1, v1), (f2, v2) in zip(points, points[1:]):
        if v1 > target >= v2:
            fraction = (target - v1) / (v2 - v1)
            return f1 * math.exp(fraction * math.log(f2 / f1))
    raise ValueError("STB sweep has no downward -3 dB crossing")


def margin(path):
    wanted = {'"phaseMargin"', '"phaseMarginFreq"'}
    return {fields[0]: float(fields[2]) for fields in values(path) if fields[0] in wanted}


def extract(psf):
    gain = trace(psf / "stb.stb", '"loopGain"', complex_trace=True)
    noise = trace(psf / "noise.noise", '"in"')
    margins = margin(psf / "stb.margin.stb")
    gain_1hz = sample(gain, 1.0)
    metrics = {
        "loop_gain_db_1hz": gain_1hz,
        "loop_bw_3db_hz": bandwidth(gain, gain_1hz - 3.0),
        "loop_ugf_hz": margins['"phaseMarginFreq"'],
        "pm_deg": margins['"phaseMargin"'],
        "irn_10hz_v_sqrt_hz": sample(noise, 10.0),
    }
    if not all(map(math.isfinite, metrics.values())):
        raise ValueError("non-finite metrics")
    return metrics


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("psf", type=Path)
    parser.add_argument("--baseline", type=Path)
    args = parser.parse_args()
    try:
        metrics = extract(args.psf)
        result = {"measurement": "spectre_stb_loop_gain", "metrics": metrics}
        passed = True
        if args.baseline:
            reference = json.loads(args.baseline.read_text(encoding="utf-8"))
            if reference["measurement"] != result["measurement"]:
                raise ValueError("baseline measurement mismatch")
            checks = {}
            for name, value in metrics.items():
                expected = reference["metrics"][name]
                tolerance = reference["verification_abs_tolerance"][name]
                checks[name] = abs(value - expected) <= tolerance
            result["comparison"] = checks
            passed = all(checks.values())
        print(json.dumps(result, indent=2, allow_nan=False))
        return 0 if passed else 1
    except (OSError, ValueError, IndexError, KeyError, subprocess.CalledProcessError) as error:
        parser.exit(2, f"metric extraction failed: {error}\n")


if __name__ == "__main__":
    raise SystemExit(main())
