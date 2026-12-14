"""Plot routing, xRC and post-layout Spectre results for the three matched routes."""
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
        "font.size": 7.0, "svg.fonttype": "none", "pdf.fonttype": 42,
        "axes.spines.top": False, "axes.spines.right": False,
        "axes.linewidth": .65, "axes.edgecolor": "#84919e",
        "axes.labelcolor": "#243140", "text.color": "#1e2d3d",
        "xtick.color": "#526273", "ytick.color": "#526273",
        "xtick.labelsize": 7.5,
        "legend.frameon": False, "savefig.facecolor": "white",
    })
    data = json.loads((root / "metrics.json").read_text())
    cases = ("std", "gnn", "pex_cal")
    labels = ("Standard A*", "GNN", "PEX calibrated")
    colors = ("#677385", "#3578a7", "#a6472b")
    styles = ("-", (0, (5, 3)), (0, (1.2, 2)))
    with (root / "bode.csv").open() as stream:
        rows = list(csv.DictReader(stream))
    freq = np.array([float(row["frequency_hz"]) for row in rows])
    assert len(freq) == 401 and np.all(np.diff(freq) > 0)

    fig = plt.figure(figsize=(7.20, 4.70), facecolor="white")
    grid = fig.add_gridspec(2, 2, left=.077, bottom=.162, top=.792, right=.97,
                           width_ratios=(1.13, 1), wspace=.31, hspace=.48)
    route, gain, response, phase = (fig.add_subplot(grid[i, j])
                                    for i, j in ((0, 0), (0, 1), (1, 0), (1, 1)))

    items = [
        ("Wirelength (µm)", "router", "total_wirelength_um", ".3f"),
        ("Vias", "router", "total_vias", "d"),
        ("Sensitive adjacencies", "common_score", "crosstalk_adjacencies", "d"),
        ("Extracted resistors", "pex", "resistor_count", "d"),
    ]
    route.set_title("a   Route geometry and extraction", loc="left", fontsize=8, fontweight="bold")
    route.axis("off")
    for i, (x, label, color) in enumerate(zip((.48, .70, .89), ("A*", "GNN", "PEX"), colors)):
        route.text(x, .81, label, transform=route.transAxes, color=color, weight="bold", ha="center")
        for j, (_, group, name, fmt) in enumerate(items):
            route.text(x, .62 - .18*j, f"{data[cases[i]][group][name]:{fmt}}",
                       transform=route.transAxes, color=color, ha="center")
    for j, (name, *_) in enumerate(items):
        route.text(0, .62 - .18*j, name, transform=route.transAxes)
    route.plot([0, 1], [.74, .74], transform=route.transAxes, color="#b7c0cb", lw=.6)

    for case, label, color, style in zip(cases, labels, colors, styles):
        for ax, metric in [(gain, "gain_db"), (phase, "phase_deg")]:
            y = [float(row[f"{case}_{metric}"]) for row in rows]
            ax.semilogx(freq, y, color=color, ls=style, lw=1.2, label=label)
    for ax, ylabel, title in [(gain, "Gain (dB)", "b   Open-loop gain"),
                              (phase, "Phase (°)", "d   Open-loop phase")]:
        ax.set_xlim(1, 1e10)
        ax.set_xticks(10.0 ** np.arange(0, 11, 2))
        ax.set_title(title, loc="left", fontsize=8, fontweight="bold")
        ax.set_ylabel(ylabel)
        ax.set_axisbelow(True)
        ax.grid(axis="y", lw=.45, color="#e0e6ed")
    gain.tick_params(labelbottom=False)
    gain.axhline(0, lw=.7, color="#84919e", zorder=0)
    phase.set_xlabel("Frequency (Hz)")

    response.set_title("c   Extracted capacitors and unity gain", loc="left", fontsize=8,
                       fontweight="bold")
    for case, color, marker in zip(cases, colors, ("o", "s", "D")):
        x, y = data[case]["pex"]["capacitor_count"], data[case]["spectre"]["ugf_mhz"]
        response.scatter(x, y, color=color, marker=marker, s=23, zorder=3,
                         edgecolor="white", lw=.45)
        dx, dy, align = {"std": (5, -2, "left"), "gnn": (-5, 2, "right"),
                         "pex_cal": (5, 2, "left")}[case]
        response.annotate(f"{x} · {y:.3f}", (x, y), xytext=(dx, dy),
                          textcoords="offset points", ha=align, va="center",
                          color=color, fontsize=6.8)
    response.set_xlabel("Extracted capacitor elements")
    response.set_ylabel("Unity gain (MHz)")
    response.margins(x=.18, y=.23)
    response.grid(lw=.45, color="#e0e6ed")
    response.set_axisbelow(True)

    fig.text(.078, .945, "PEX feedback in an automatically routed SMIC55 OTA",
             fontsize=13, weight="bold", va="top")
    fig.text(.078, .89, "Six matched transistors · Calibre LVS CORRECT and xRC TYP · Spectre TT, 27 °C",
             fontsize=7.5, color=colors[0], va="top")
    fig.legend(*gain.get_legend_handles_labels(), loc="upper right", ncol=3,
               bbox_to_anchor=(.972, .885), handlelength=2.1, columnspacing=1.3)
    fig.text(.078, .055,
             "One layout per configuration. Capacitor counts describe extracted elements. "
             "The 1 pF testbench load is excluded.",
             fontsize=6.8, color=colors[0])
    fig.savefig(output.with_suffix(".png"), dpi=300)
    if qa_pdf:
        fig.savefig(qa_pdf.with_suffix(".pdf"))
        fig.savefig(qa_pdf.with_suffix(".svg"))
    plt.close(fig)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("evidence", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--qa-pdf", type=Path)
    opts = parser.parse_args()
    main(opts.evidence, opts.output, opts.qa_pdf)
