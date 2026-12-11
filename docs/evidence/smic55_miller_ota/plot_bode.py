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
pre, before = measure(root / "pre")
post, after = measure(root / "post")

for case, measured in (("pre", before), ("post", after)):
    expected = json.loads((root / case / "metrics.json").read_text())
    assert all(math.isclose(value, expected[key], rel_tol=1e-10)
               for key, value in measured.items())

def stimulus(case):
    return (root / case / "input.scs").read_text().split("VSS (", 1)[1]

assert stimulus("pre") == stimulus("post")
netlist_files = sorted((root / "post").glob("*.pex.scs*"))
assert len(netlist_files) == 3
counts = {"resistor": 0, "capacitor": 0}
for path in netlist_files:
    for component in re.findall(
        r"^\w+\s*\([^)]*\)\s*(capacitor|resistor)\b",
        path.read_text(), re.MULTILINE,
    ):
        counts[component] += 1
calibre = json.loads((root / "calibre.json").read_text())["detail"]["receipt"]["result"]
assert calibre["lvs"]["result"] == calibre["pex"]["extraction_lvs"] == "CORRECT"
assert calibre["pex"]["exit_code"] == 0
assert counts["resistor"] == calibre["pex"]["resistor_count"]
assert counts["capacitor"] == calibre["pex"]["capacitor_count"]

with (root / "bode.csv").open("w", newline="") as stream:
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(["frequency_hz", "pre_gain_db", "pre_phase_deg",
                     "post_gain_db", "post_phase_deg"])
    for left, right in zip(pre, post, strict=True):
        assert left[0] == right[0]
        writer.writerow([*left, *right[1:]])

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

fig, (gain, phase) = plt.subplots(
    2, 1, sharex=True, figsize=(7.1, 4.2), layout="constrained",
    gridspec_kw={"height_ratios": (1.14, 1)},
)
for sweep, metrics, color, style, label in (
    (pre, before, "#525a65", "--", "Pre-layout"),
    (post, after, "#0f6987", "-", "Post-layout xRC"),
):
    freq, magnitude, angle = zip(*sweep)
    ugb = metrics["ugb_hz"]
    gain.semilogx(freq, magnitude, color=color, linestyle=style, linewidth=1.45, label=label)
    phase.semilogx(freq, angle, color=color, linestyle=style, linewidth=1.45)
    gain.plot(ugb, 0, "o", color=color, markersize=4, zorder=4)
    phase.plot(ugb, metrics["phase_margin_deg"] - 180, "o", color=color, markersize=4, zorder=4)

for ax, letter in ((gain, "a"), (phase, "b")):
    ax.set_axisbelow(True)
    ax.grid(True, color="#e2e7eb", linewidth=.55)
    ax.text(-.082, .95, letter, transform=ax.transAxes, weight="bold", fontsize=10)

gain.set_title("SMIC55 two-stage Miller OTA", loc="left", fontsize=11, weight="bold")
gain.text(.998, 1.025, "TT  ·  27 °C  ·  1.2 V  ·  1 pF", transform=gain.transAxes,
          ha="right", va="bottom", color="#525a65")
gain.set_ylabel("Open-loop gain (dB)")
gain.yaxis.set_major_locator(MultipleLocator(30))
gain.axhline(0, color="#89919a", linewidth=.75, zorder=1)
gain.legend(loc="upper right")
phase.set_ylabel("Open-loop phase (°)")
phase.set_xlabel("Frequency (Hz)")
phase.yaxis.set_major_locator(MultipleLocator(90))
phase.axhline(-180, color="#89919a", linewidth=.75, zorder=1)
phase.set_xlim(1, 1e10)
phase.xaxis.set_major_locator(LogLocator(base=10, numticks=11))

output = Path(sys.argv[1]).with_suffix(".png")
fig.savefig(output, format="png", dpi=300, facecolor="white")
if len(sys.argv) == 3:
    vector_dir = Path(sys.argv[2])
    fig.savefig(vector_dir / "bode.pdf", format="pdf")
    fig.savefig(vector_dir / "bode.svg", format="svg")
