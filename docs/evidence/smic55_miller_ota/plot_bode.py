"""Regenerate Figure 9 and check the archived DC, AC and xRC results."""
import csv
import json
import math
import re
import sys
from pathlib import Path

import matplotlib as mpl

mpl.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.ticker import LogLocator, MultipleLocator

from measure import measure

root = Path(__file__).resolve().parent
fix = root.parent / "smic55_miller_ota_pex_fix"
cases = (
    (root / "pre", "pre", "Pre-layout", "#59616a", "--"),
    (root / "post", "before", "Post-layout before fix", "#b15c35", ":"),
    (fix / "post", "after", "Post-layout after fix", "#0d6c83", "-"),
)
responses, metrics = [], []
stimulus = None
for run, case, *_ in cases:
    sweep, measured = measure(run)
    expected = json.loads((run / "metrics.json").read_text())
    assert all(math.isclose(value, expected[key], rel_tol=1e-10)
               for key, value in measured.items())
    deck = (run / "input.scs").read_text().split("VSS (", 1)[1]
    deck = [line for line in deck.splitlines() if not line.startswith("save ")]
    if stimulus is None:
        stimulus = deck
    assert stimulus == deck
    if case != "pre":
        counts = {"resistor": 0, "capacitor": 0}
        files = sorted(run.glob("*.pex.scs*"))
        assert len(files) == 3
        for path in files:
            for component in re.findall(
                r"^\w+\s*\([^)]*\)\s*(capacitor|resistor)\b",
                path.read_text(), re.MULTILINE,
            ):
                counts[component] += 1
        calibre = json.loads((run.parent / "calibre.json").read_text())["detail"]["receipt"]["result"]
        assert calibre["lvs"]["result"] == calibre["pex"]["extraction_lvs"] == "CORRECT"
        assert calibre["pex"]["exit_code"] == 0
        for kind, key in (("resistor", "parasitic_r"), ("capacitor", "parasitic_c")):
            assert counts[kind] == calibre["pex"][kind + "_count"] == expected[key]
    responses.append(sweep)
    metrics.append(measured)

with (root / "bode.csv").open("w", newline="") as stream:
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(["frequency_hz", *(f"{case}_{metric}" for _, case, *_ in cases
                      for metric in ("gain_db", "phase_deg"))])
    for points in zip(*responses, strict=True):
        frequency = points[0][0]
        assert all(point[0] == frequency for point in points)
        writer.writerow([frequency, *(value for point in points for value in point[1:])])

mpl.rcParams.update({
    "font.family": "sans-serif",
    "font.sans-serif": ["Arial", "Helvetica", "DejaVu Sans"],
    "font.size": 8,
    "axes.spines.top": False,
    "axes.spines.right": False,
    "axes.linewidth": 0.7,
    "legend.frameon": False,
    "pdf.fonttype": 42,
    "svg.fonttype": "none",
})

fig = plt.figure(figsize=(7.5, 4.7), layout="constrained")
layout = fig.add_gridspec(1, 2, width_ratios=(1.63, 1))
left = layout[0].subgridspec(2, 1)
right = layout[1].subgridspec(2, 2, wspace=.16)
gain = fig.add_subplot(left[0])
phase = fig.add_subplot(left[1], sharex=gain)
for sweep, values, (_, case, label, color, style) in zip(responses, metrics, cases, strict=True):
    freq, magnitude, angle = zip(*sweep)
    unity = values["ugb_hz"]
    opts = dict(color=color, linestyle=style, linewidth=1.5 if case == "after" else 1.25)
    gain.semilogx(freq, magnitude, label=label, **opts)
    phase.semilogx(freq, angle, **opts)
    gain.plot(unity, 0, "o", color=color, markersize=3.5, zorder=4)
    phase.plot(unity, values["phase_margin_deg"] - 180, "o",
               color=color, markersize=3.5, zorder=4)

for ax in (gain, phase):
    ax.set_axisbelow(True)
    ax.grid(True, color="#e2e7eb", linewidth=.55)
gain.set_title("Open-loop AC response", loc="left", fontsize=9, weight="bold")
gain.set_ylabel("Gain (dB)")
gain.yaxis.set_major_locator(MultipleLocator(30))
gain.axhline(0, color="#89919a", linewidth=.75, zorder=1)
gain.legend(loc="upper right", fontsize=7)
gain.tick_params(labelbottom=False)
phase.set_ylabel("Phase (°)")
phase.set_xlabel("Frequency (Hz)")
phase.yaxis.set_major_locator(MultipleLocator(90))
phase.axhline(-180, color="#89919a", linewidth=.75, zorder=1)
phase.set_xlim(1, 1e10)
phase.xaxis.set_major_locator(LogLocator(base=10, numticks=7))

specs = (
    ("Gain at 1 Hz (dB)", "gain_db", 1, 65, 90, [0, 30, 60, 90]),
    ("UGB (MHz)", "ugb_hz", 1e6, 20, 34, [0, 10, 20, 30]),
    ("Phase margin (°)", "phase_margin_deg", 1, 55, 84, [0, 25, 50, 75]),
    ("DC output (V)", "vout_v", 1, (.45, .75), 1.25, [0, .4, .8, 1.2]),
)
colors = [case[3] for case in cases]
for slot, (title, key, scale, target, ymax, ticks) in enumerate(specs):
    ax = fig.add_subplot(right[slot // 2, slot % 2])
    vals = [m[key] / scale for m in metrics]
    ax.set_title(title, loc="left", fontsize=8, weight="bold")
    if isinstance(target, tuple):
        ax.axhspan(*target, color="#e5eff0", zorder=0)
    else:
        ax.axhline(target, color="#89919a", linestyle="--", linewidth=.8, zorder=1)
    bars = ax.bar(range(3), vals, color=colors, width=.65, zorder=2)
    ax.bar_label(bars, fmt="%.3f" if key == "vout_v" else "%.1f", fontsize=6.5, padding=2)
    ax.set_ylim(0, ymax)
    ax.set_yticks(ticks)
    ax.set_xticks([])
    ax.tick_params(axis="y", labelsize=7, length=2)
fig.suptitle("SMIC55 two-stage Miller OTA  ·  TT, 27 °C, 1.2 V, 1 pF",
             fontsize=11, weight="bold")

fig.savefig(Path(sys.argv[1]).with_suffix(".png"), dpi=300, facecolor="white")
if len(sys.argv) == 3:
    fig.savefig(Path(sys.argv[2]) / "bode.pdf")
    fig.savefig(Path(sys.argv[2]) / "bode.svg")
