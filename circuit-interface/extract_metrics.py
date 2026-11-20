import subprocess
import re
import math
import json
from pathlib import Path

PSF_DIR = Path("psf_python")
OUTPUT_JSON = Path("metrics.json")


def run_psf(psf_file):
    """
    调用 Cadence 自带 psf 工具，
    把二进制 PSF/PSFXL 结果转换成文本。
    """
    result = subprocess.run(
        ["psf", "-i", str(psf_file)],
        capture_output=True,
        text=True,
        check=True
    )
    return result.stdout


# ============================================================
# Design Variables
# ============================================================

def parse_design_variables():
    """
    从 designParamVals.info 中读取设计变量。

    当前第一版 Harness 只提取：
        Ib
        Cc
        Rz
    """

    file_path = PSF_DIR / "designParamVals.info"

    text = file_path.read_text()

    lines = [line.strip() for line in text.splitlines()]

    # --------------------------------------------------------
    # 找 TYPE 区域中的变量顺序
    # --------------------------------------------------------

    type_start = None
    value_start = None

    for i, line in enumerate(lines):
        if line == "TYPE":
            type_start = i

        if line == "VALUE":
            value_start = i
            break

    if type_start is None or value_start is None:
        raise RuntimeError(
            "无法在 designParamVals.info 中找到 TYPE / VALUE"
        )

    variable_names = []

    pattern = re.compile(
        r'^"([^"]+)"\s+FLOAT\s+DOUBLE'
    )

    for line in lines[type_start + 1:value_start]:
        m = pattern.match(line)

        if m:
            variable_names.append(
                m.group(1)
            )

    # --------------------------------------------------------
    # 读取 VALUE 区域中的数值
    # --------------------------------------------------------

    values = []

    number_pattern = re.compile(
        r'^[Ee0-9+\-.]+$'
    )

    # VALUE 后面前两行通常是：
    #
    # "top-level" "top-level" (
    #
    # 所以直接扫描所有纯数字行即可
    for line in lines[value_start + 1:]:

        if number_pattern.match(line):
            values.append(
                float(line)
            )

    if len(values) < len(variable_names):
        raise RuntimeError(
            "designParamVals.info 中变量数量与数值数量不匹配"
        )

    all_variables = dict(
        zip(
            variable_names,
            values
        )
    )

    # 第一版只保留我们已经人工研究过的三个变量
    required_variables = [
        "Ib",
        "Cc",
        "Rz"
    ]

    design_variables = {}

    for name in required_variables:

        if name not in all_variables:
            raise RuntimeError(
                f"没有找到设计变量 {name}"
            )

        design_variables[name] = (
            all_variables[name]
        )

    return design_variables


# ============================================================
# AC
# ============================================================

def parse_ac():

    text = run_psf(
        PSF_DIR / "ac.ac"
    )

    freq = None
    data = []

    freq_pattern = re.compile(
        r'^"freq"\s+([Ee0-9+\-.]+)'
    )

    vout_pattern = re.compile(
        r'^"Vout"\s+\(\s*'
        r'([Ee0-9+\-.]+)\s+'
        r'([Ee0-9+\-.]+)\s*\)'
    )

    for line in text.splitlines():

        line = line.strip()

        m = freq_pattern.match(line)

        if m:
            freq = float(
                m.group(1)
            )
            continue

        m = vout_pattern.match(line)

        if m and freq is not None:

            real = float(
                m.group(1)
            )

            imag = float(
                m.group(2)
            )

            magnitude = math.hypot(
                real,
                imag
            )

            gain_db = (
                20.0
                *
                math.log10(
                    magnitude
                )
            )

            phase_deg = math.degrees(
                math.atan2(
                    imag,
                    real
                )
            )

            data.append({
                "freq": freq,
                "gain_db": gain_db,
                "phase_deg": phase_deg
            })

    return data


# ============================================================
# Noise
# ============================================================

def parse_noise():

    text = run_psf(
        PSF_DIR / "noise.noise"
    )

    freq = None
    data = []

    freq_pattern = re.compile(
        r'^"freq"\s+([Ee0-9+\-.]+)'
    )

    noise_pattern = re.compile(
        r'^"in"\s+([Ee0-9+\-.]+)'
    )

    for line in text.splitlines():

        line = line.strip()

        m = freq_pattern.match(line)

        if m:
            freq = float(
                m.group(1)
            )
            continue

        m = noise_pattern.match(line)

        if m and freq is not None:

            noise = float(
                m.group(1)
            )

            data.append({
                "freq": freq,
                "irn": noise
            })

    return data


# ============================================================
# Interpolation
# ============================================================

def interpolate_crossing(
    x1,
    y1,
    x2,
    y2,
    target_y
):

    ratio = (
        (target_y - y1)
        /
        (y2 - y1)
    )

    return (
        x1
        +
        ratio
        *
        (x2 - x1)
    )


def interpolate_at_frequency(
    x1,
    y1,
    x2,
    y2,
    target_x
):

    lx1 = math.log10(x1)
    lx2 = math.log10(x2)
    lxt = math.log10(target_x)

    ratio = (
        (lxt - lx1)
        /
        (lx2 - lx1)
    )

    return (
        y1
        +
        ratio
        *
        (y2 - y1)
    )


# ============================================================
# Metrics
# ============================================================

def extract_metrics():

    ac = parse_ac()
    noise = parse_noise()

    if not ac:
        raise RuntimeError(
            "没有读取到 AC 数据"
        )

    if not noise:
        raise RuntimeError(
            "没有读取到 Noise 数据"
        )

    # --------------------------------------------------------
    # Gain @ 1 Hz
    # --------------------------------------------------------

    gain_1hz_point = min(
        ac,
        key=lambda p: abs(
            p["freq"] - 1.0
        )
    )

    gain_db_1hz = (
        gain_1hz_point[
            "gain_db"
        ]
    )

    # --------------------------------------------------------
    # UGF + Phase @ UGF
    # --------------------------------------------------------

    ugf = None
    phase_at_ugf = None

    for p1, p2 in zip(
        ac[:-1],
        ac[1:]
    ):

        g1 = p1[
            "gain_db"
        ]

        g2 = p2[
            "gain_db"
        ]

        if (
            g1 >= 0.0
            and
            g2 <= 0.0
        ):

            ugf = interpolate_crossing(
                p1["freq"],
                g1,
                p2["freq"],
                g2,
                0.0
            )

            phase_at_ugf = (
                interpolate_at_frequency(
                    p1["freq"],
                    p1["phase_deg"],
                    p2["freq"],
                    p2["phase_deg"],
                    ugf
                )
            )

            break

    if ugf is None:
        raise RuntimeError(
            "没有找到 0 dB crossing"
        )

    # --------------------------------------------------------
    # PM
    # --------------------------------------------------------

    pm = (
        180.0
        +
        phase_at_ugf
    )

    # --------------------------------------------------------
    # IRN @ 10 Hz
    # --------------------------------------------------------

    noise_10hz_point = min(
        noise,
        key=lambda p: abs(
            p["freq"] - 10.0
        )
    )

    irn_10hz = (
        noise_10hz_point[
            "irn"
        ]
    )

    return {
        "gain_db_1hz":
            gain_db_1hz,

        "ugf_hz":
            ugf,

        "phase_at_ugf_deg":
            phase_at_ugf,

        "pm_deg":
            pm,

        "irn_10hz_v_sqrt_hz":
            irn_10hz
    }


# ============================================================
# Main
# ============================================================

if __name__ == "__main__":

    design_variables = (
        parse_design_variables()
    )

    metrics = (
        extract_metrics()
    )

    result = {
        "circuit":
            "TC2_stage",

        "design_variables":
            design_variables,

        "metrics":
            metrics
    }

    # --------------------------------------------------------
    # 写 JSON
    # --------------------------------------------------------

    with open(
        OUTPUT_JSON,
        "w"
    ) as f:

        json.dump(
            result,
            f,
            indent=2
        )

    # --------------------------------------------------------
    # 终端打印
    # --------------------------------------------------------

    print(
        "=== TC2_stage Result ==="
    )

    print()

    print(
        "[Design Variables]"
    )

    print(
        f"Ib = "
        f"{design_variables['Ib']:.6e} A"
    )

    print(
        f"Cc = "
        f"{design_variables['Cc']:.6e} F"
    )

    print(
        f"Rz = "
        f"{design_variables['Rz']:.6f} ohm"
    )

    print()

    print(
        "[Metrics]"
    )

    print(
        f"Gain @ 1 Hz  = "
        f"{metrics['gain_db_1hz']:.6f} dB"
    )

    print(
        f"UGF          = "
        f"{metrics['ugf_hz']:.6e} Hz"
    )

    print(
        f"Phase @ UGF  = "
        f"{metrics['phase_at_ugf_deg']:.6f} deg"
    )

    print(
        f"PM           = "
        f"{metrics['pm_deg']:.6f} deg"
    )

    print(
        f"IRN @ 10 Hz  = "
        f"{metrics['irn_10hz_v_sqrt_hz']:.6e} "
        f"V/sqrt(Hz)"
    )

    print()

    print(
        f"Saved to: {OUTPUT_JSON}"
    )
