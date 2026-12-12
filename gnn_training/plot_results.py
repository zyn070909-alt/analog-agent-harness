"""Render the held-out ablation and checkpoint loss from the saved measurements."""
import argparse
import json
from pathlib import Path

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

HERE = Path(__file__).resolve().parent
FILENAME = "fig10_gnn_training_and_ablation.png"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, nargs="?", default=HERE.parent / "docs/figures" / FILENAME)
    parser.add_argument("--audit-dir", type=Path, help="Optional directory for PDF and SVG checks")
    args = parser.parse_args()
    result = json.loads((HERE / "results.json").read_text())
    plt.rcParams.update({
        "font.family": "sans-serif", "font.sans-serif": ["DejaVu Sans", "Arial"], "font.size": 8, "axes.labelsize": 8,
        "axes.titlesize": 9, "axes.spines.top": False, "axes.spines.right": False,
        "axes.linewidth": .7, "xtick.labelsize": 7.5, "ytick.labelsize": 7.5,
        "legend.fontsize": 7, "pdf.fonttype": 42, "svg.fonttype": "none",
    })
    colors = ("#707A84", "#007A78", "#184C94")
    width_mm = 180
    fig, (loss, ablation) = plt.subplots(
        1, 2, figsize=(width_mm / 25.4, 80 / 25.4), gridspec_kw={"width_ratios": (1, 1.12)}
    )
    fig.subplots_adjust(left=.09, right=.974, bottom=.20, top=.86, wspace=.34)

    for depth, color in zip((1, 3), colors[1:]):
        fit = result["training"][f"gnn_{depth}_layer"]
        epochs = [row["epoch"] for row in fit["loss"]]
        for key, linestyle in (("train_loss", "-"), ("val_loss", "--")):
            label = f"{depth} layer · {'Train' if key == 'train_loss' else 'Validation'}"
            loss.plot(epochs, [row[key] for row in fit["loss"]], linestyle=linestyle,
                      color=color, linewidth=1.15, label=label)
    checkpoint = result["training"]["gnn_3_layer"]["checkpoint_epoch"]
    loss.axvline(checkpoint, color="#93999E", linewidth=.7, linestyle=":")
    loss.set(xlabel="Epoch", ylabel="Joint binary cross-entropy", yscale="log", xlim=(0, 101))
    loss.set_xticks([1, 25, 50, 75, 100])
    loss.legend(loc="center right", frameon=False, borderaxespad=.25)

    x = np.arange(2)
    for i, (key, label, color) in enumerate(zip(
        ("fixed_heuristic", "gnn_1_layer", "gnn_3_layer"),
        ("Fixed heuristic", "1-layer GNN", "3-layer GNN"), colors
    )):
        values = [result["test"][key]["all"][task]["f1"] for task in ("pairs", "nets")]
        bars = ablation.bar(x + .23 * (i - 1), values, .21, label=label, color=color)
        ablation.bar_label(bars, labels=[f"{v:.3f}" for v in values], padding=2.5, fontsize=6.5)
    ablation.set_xticks(x, ["Symmetry pairs", "Sensitive nets"])
    ablation.set(ylim=(0., 1.30), ylabel="Held-out micro-F1")
    ablation.set_yticks(np.arange(0., 1.01, .25))
    ablation.legend(loc="upper center", ncols=3, columnspacing=.72, handlelength=1., frameon=False)
    ablation.grid(axis="y", color="#E2E5E7", linewidth=.6)
    ablation.set_axisbelow(True)
    for ax, panel, title in [(loss, "a", "Training and validation"),
                             (ablation, "b", "Held-out topology ablation")]:
        ax.set_title(title, loc="left", pad=9)
        ax.text(-.14, 1.08, panel, transform=ax.transAxes, weight="bold", fontsize=10)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    fig.savefig(args.output, dpi=300, facecolor="white")
    if args.audit_dir:
        args.audit_dir.mkdir(parents=True, exist_ok=True)
        fig.savefig(args.audit_dir / "fig10.pdf", facecolor="white")
        fig.savefig(args.audit_dir / "fig10.svg", facecolor="white")
    plt.close(fig)


if __name__ == "__main__":
    main()
