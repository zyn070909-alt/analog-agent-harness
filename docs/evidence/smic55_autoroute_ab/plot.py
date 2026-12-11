"""Render the paired SMIC55 routing, xRC and Spectre comparison."""
import argparse
import csv
import json
from pathlib import Path

import matplotlib as mpl
import matplotlib.pyplot as plt
import numpy as np


def main(root, output, qa_pdf):
    mpl.rcParams.update({
        "font.family": "sans-serif", "font.sans-serif": ["Arial", "DejaVu Sans"],
        "font.size": 9, "svg.fonttype": "none", "pdf.fonttype": 42,
        "axes.spines.top": False, "axes.spines.right": False,
        "axes.linewidth": .7, "axes.edgecolor": "#8290a0",
        "axes.labelcolor": "#223143", "text.color": "#1e2d3d",
        "xtick.color": "#526273", "ytick.color": "#526273",
        "legend.frameon": False, "savefig.facecolor": "white",
    })
    data = json.loads((root / "metrics.json").read_text())
    std, gnn = data["std"], data["gnn"]
    with (root / "bode.csv").open() as stream:
        rows = list(csv.reader(stream))
    freq, gs, ps, gg, pg = np.array(rows[1:], dtype=float).T
    assert len(freq) == 401 and np.all(np.diff(freq) > 0)
    fig = plt.figure(figsize=(10.8, 5.5), facecolor="white")
    grid = fig.add_gridspec(2, 2, left=.187, bottom=.21, top=.788, right=.965,
                           width_ratios=(1.15, 1), wspace=.38, hspace=.37)
    change = fig.add_subplot(grid[:, 0])
    gain = fig.add_subplot(grid[0, 1])
    phase = fig.add_subplot(grid[1, 1], sharex=gain)
    slate, blue, rust = "#506479", "#186c95", "#b45d39"

    items = [
        ("Wirelength (µm)", "router", "total_wirelength_um", ".3f"),
        ("Vias", "router", "total_vias", "d"),
        ("Sensitive adjacencies", "common_score", "crosstalk_adjacencies", "d"),
        ("Weighted router cost", "common_score", "parasitic_cost_gnn_weights", ".3f"),
        ("xRC resistors", "pex", "resistor_count", "d"),
        ("xRC capacitors", "pex", "capacitor_count", "d"),
    ]
    for row, (_, group, name, fmt) in enumerate(items):
        a, b = std[group][name], gnn[group][name]
        delta = (b / a - 1) * 100
        color = blue if delta < 0 else rust
        change.barh(row, delta, height=.47, color=color, zorder=2)
        change.text(-36.5, row - .34, f"{a:{fmt}} → {b:{fmt}}  ({delta:+.2f}%)",
                    ha="left", va="bottom", fontsize=8, zorder=3)
    change.set_ylim(len(items) - .44, -.68)
    change.set_xlim(-38, 13)
    change.set_yticks(np.arange(len(items)), [x[0] for x in items])
    change.tick_params(axis="y", length=0, pad=7)
    change.axvline(0, color="#8390a0", lw=.8)
    change.grid(axis="x", lw=.55, color="#e0e6ed")
    change.set_axisbelow(True)
    change.set_xlabel("Change from standard A* (%)")
    change.set_title("a   Route and extracted parasitics", loc="left", fontsize=11, pad=14)

    for ax, ys, yg, ylabel, panel in [(gain, gs, gg, "Gain (dB)", "b"),
                                        (phase, ps, pg, "Phase (°)", "c")]:
        ax.semilogx(freq, ys, color=slate, lw=2.1, label="Standard A*")
        ax.semilogx(freq, yg, color=blue, lw=1.6, ls=(0, (4.0, 2.5)), label="GNN-guided")
        ax.set_xlim(1, 1e10)
        ax.grid(axis="y", lw=.55, color="#e0e6ed")
        ax.set_axisbelow(True)
        ax.set_ylabel(ylabel)
        ax.set_title(f"{panel}   Post-layout {ylabel.split()[0].lower()}", loc="left", fontsize=11)
    phase.set_xticks(10.0 ** np.arange(0, 11, 2))
    gain.tick_params(axis="x", labelbottom=False)
    gain.axhline(0, lw=.7, color="#8896a3", zorder=0)
    phase.set_xlabel("Frequency (Hz)")
    gain.legend(loc="lower left", fontsize=8)

    fig.text(.052, .952, "Automatic routing of a six-transistor SMIC55 OTA",
             fontsize=17, weight="bold", va="top")
    fig.text(.052, .886, "Identical placement · Both LVS CORRECT · Calibre xRC TYP · Spectre TT, 27 °C",
             fontsize=9, color=slate, va="top")
    fig.text(.052, .092, "One matched pair of layouts. Router cost and adjacencies scored with identical evaluation hints.",
             fontsize=8, color=slate)
    fig.text(.052, .055,
             f"Unity-gain frequency  {std['spectre']['ugf_mhz']:.3f} → {gnn['spectre']['ugf_mhz']:.3f} MHz"
             f"     |     Phase margin  {std['spectre']['phase_margin_deg']:.3f} → {gnn['spectre']['phase_margin_deg']:.3f}°",
             fontsize=8, color=slate)
    fig.savefig(output.with_suffix(".png"), dpi=300)
    if qa_pdf:
        fig.savefig(qa_pdf.with_suffix(".pdf"))
        fig.savefig(qa_pdf.with_suffix(".svg"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("evidence", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--qa-pdf", type=Path)
    opts = parser.parse_args()
    main(opts.evidence, opts.output, opts.qa_pdf)
