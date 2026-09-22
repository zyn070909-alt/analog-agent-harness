#!/usr/bin/env python3
import json
import math
import re
import subprocess
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parent
PSF_DIR = BASE_DIR / "psf_python"
OUTPUT_JSON = BASE_DIR / "metrics.json"


def run_psf(psf_file: Path) -> str:
    result = subprocess.run(
        ["psf", "-i", str(psf_file)],
        capture_output=True,
        text=True,
        check=True,
    )
    return result.stdout


def parse_design_variables():
    path = PSF_DIR / "designParamVals.info"
    text = path.read_text(encoding="utf-8", errors="ignore")
    lines = [x.strip() for x in text.splitlines()]

    type_idx = lines.index("TYPE")
    value_idx = lines.index("VALUE")

    names = []
    for line in lines[type_idx + 1:value_idx]:
        m = re.match(r'"([^"]+)"\s+FLOAT\s+DOUBLE', line)
        if m:
            names.append(m.group(1))

    values = []
    in_value_block = False
    for line in lines[value_idx + 1:]:
        if line.endswith("("):
            in_value_block = True
            continue
        if in_value_block and line == ")":
            break
        if in_value_block:
            try:
                values.append(float(line))
            except ValueError:
                pass

    if len(values) < len(names):
        raise RuntimeError("designParamVals.info 中变量数量与数值数量不匹配")

    data = dict(zip(names, values))
    return {k: data[k] for k in ("Ib", "Cc", "Rz")}


def parse_xy(text: str):
    pairs = []
    for line in text.splitlines():
        nums = re.findall(r'[-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?', line)
        if len(nums) >= 2:
            try:
                x = float(nums[0])
                y = float(nums[1])
                pairs.append((x, y))
            except ValueError:
                pass
    return pairs


def parse_complex_xy(text: str):
    rows = []
    for line in text.splitlines():
        nums = re.findall(r'[-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?', line)
        if len(nums) >= 3:
            try:
                rows.append((float(nums[0]), float(nums[1]), float(nums[2])))
            except ValueError:
                pass
    return rows


def interp_x_for_y0(xs, ys):
    for i in range(len(xs) - 1):
        y1, y2 = ys[i], ys[i + 1]
        if (y1 >= 0 >= y2) or (y1 <= 0 <= y2):
            x1, x2 = xs[i], xs[i + 1]
            if y2 == y1:
                return x1
            t = (0 - y1) / (y2 - y1)
            return x1 + t * (x2 - x1)
    raise RuntimeError("未找到 0 dB 交点")


def interp_y(xs, ys, x):
    for i in range(len(xs) - 1):
        if xs[i] <= x <= xs[i + 1]:
            x1, x2 = xs[i], xs[i + 1]
            y1, y2 = ys[i], ys[i + 1]
            if x2 == x1:
                return y1
            t = (x - x1) / (x2 - x1)
            return y1 + t * (y2 - y1)
    raise RuntimeError("插值点超出范围")


def extract_ac():
    text = run_psf(PSF_DIR / "ac.ac")
    rows = parse_complex_xy(text)
    if not rows:
        raise RuntimeError("无法解析 ac.ac")

    freq = [r[0] for r in rows]
    comp = [complex(r[1], r[2]) for r in rows]
    mag_db = [20 * math.log10(abs(z)) for z in comp]
    phase = [math.degrees(math.atan2(z.imag, z.real)) for z in comp]

    gain_1hz = interp_y(freq, mag_db, 1.0)
    ugf = interp_x_for_y0(freq, mag_db)
    phase_ugf = interp_y(freq, phase, ugf)
    pm = 180.0 + phase_ugf

    return gain_1hz, ugf, phase_ugf, pm


def extract_noise():
    text = run_psf(PSF_DIR / "noise.noise")
    pairs = parse_xy(text)
    if not pairs:
        raise RuntimeError("无法解析 noise.noise")

    freq = [p[0] for p in pairs]
    noise = [p[1] for p in pairs]
    return interp_y(freq, noise, 10.0)


def main():
    design = parse_design_variables()
    gain, ugf, phase_ugf, pm = extract_ac()
    irn = extract_noise()

    result = {
        "circuit": "TC2_stage",
        "design_variables": design,
        "metrics": {
            "gain_db_1hz": gain,
            "ugf_hz": ugf,
            "phase_at_ugf_deg": phase_ugf,
            "pm_deg": pm,
            "irn_10hz_v_sqrt_hz": irn,
        },
    }

    print("=== TC2_stage Result ===\n")
    print("[Design Variables]")
    print(f"Ib = {design['Ib']:.6e} A")
    print(f"Cc = {design['Cc']:.6e} F")
    print(f"Rz = {design['Rz']:.6f} ohm\n")
    print("[Metrics]")
    print(f"Gain @ 1 Hz  = {gain:.6f} dB")
    print(f"UGF          = {ugf:.6e} Hz")
    print(f"Phase @ UGF  = {phase_ugf:.6f} deg")
    print(f"PM           = {pm:.6f} deg")
    print(f"IRN @ 10 Hz  = {irn:.6e} V/sqrt(Hz)")

    OUTPUT_JSON.write_text(
        json.dumps(result, indent=2, ensure_ascii=False),
        encoding="utf-8",
    )
    print(f"\nSaved to: {OUTPUT_JSON.name}")


if __name__ == "__main__":
    main()
