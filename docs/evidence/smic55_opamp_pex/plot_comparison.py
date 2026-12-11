"""Render the same-condition OA versus PEX comparison at 300 dpi."""

import argparse
import csv
import json
from pathlib import Path

import matplotlib as mpl
import matplotlib.pyplot as plt
import numpy as np
from matplotlib.font_manager import FontProperties
from matplotlib.lines import Line2D


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('evidence', type=Path)
    parser.add_argument('font', type=Path, help='Chinese TrueType font, e.g. Heiti SC or Noto Sans SC')
    parser.add_argument('output', type=Path, help='Output .png path')
    parser.add_argument('--qa-pdf', type=Path, help='Optional QA .pdf path')
    parser.add_argument('--qa-svg', type=Path, help='Optional QA .svg path')
    args = parser.parse_args()

    mpl.rcParams.update({
        'font.family': 'sans-serif',
        'font.sans-serif': ['Arial', 'DejaVu Sans'],
        'font.size': 8,
        'svg.fonttype': 'none',
        'pdf.fonttype': 42,
        'axes.spines.top': False,
        'axes.spines.right': False,
        'axes.linewidth': 0.7,
        'axes.edgecolor': '#657384',
        'axes.labelcolor': '#223143',
        'text.color': '#1e2d3d',
        'xtick.color': '#526273',
        'ytick.color': '#526273',
        'legend.frameon': False,
        'savefig.facecolor': 'white',
    })
    chinese = FontProperties(fname=args.font)
    with (args.evidence / 'bode.csv').open() as stream:
        rows = list(csv.reader(stream))
    frequency, pre_gain, pre_phase, post_gain, post_phase = np.array(rows[1:], dtype=float).T
    assert len(frequency) == 401 and np.all(frequency > 0) and np.all(np.diff(frequency) > 0)
    values = json.loads((args.evidence / 'metrics.json').read_text())
    pre, post = values['pre'], values['post']

    fig = plt.figure(figsize=(9.6, 6.2), facecolor='white')
    grid = fig.add_gridspec(3, 5, left=0.086, right=0.967, bottom=0.125, top=0.828,
                           height_ratios=(1.15, 1.0, 0.98), hspace=0.80, wspace=0.53)
    gain = fig.add_subplot(grid[0, :])
    phase = fig.add_subplot(grid[1, :], sharex=gain)
    pre_color, post_color = '#52687e', '#c3502c'
    for axis, first, second in [(gain, pre_gain, post_gain), (phase, pre_phase, post_phase)]:
        axis.plot(frequency, first, color=pre_color, lw=1.9, solid_capstyle='round')
        axis.plot(frequency, second, color=post_color, lw=1.5, linestyle=(0, (4.8, 2.2)))
        axis.set_xscale('log')
        axis.set_xlim(frequency[0], frequency[-1])
        axis.grid(axis='y', lw=0.55, color='#dfe6ed')
        axis.set_axisbelow(True)
        axis.set_xticks(10.0 ** np.arange(0, 11, 2))
    gain.tick_params(axis='x', labelbottom=False)
    gain.axhline(0, color='#93a0ae', lw=0.85, zorder=0)
    for color, item in [(pre_color, pre), (post_color, post)]:
        gain.plot(item['ugb_hz'], 0, 'o', color=color, ms=3.5, mfc='white', mew=0.9)
        phase.plot(item['ugb_hz'], item['phase_margin_deg'] - 180,
                   'o', color=color, ms=3.5, mfc='white', mew=0.9)
    gain.set_ylabel('增益 (dB)', fontproperties=chinese, fontsize=9)
    phase.set_ylabel('相位 (°)', fontproperties=chinese, fontsize=9)
    phase.set_xlabel('频率 (Hz)', fontproperties=chinese, fontsize=9)
    fig.text(0.086, 0.952, 'SMIC55 OTA 版图前后仿真对比', fontproperties=chinese, fontsize=18)
    fig.text(0.087, 0.909, 'TT · 27 °C · VDD 1.2 V · CL 1 pF · VCM 0.7 V · IBIAS 40 µA',
             fontsize=9, color='#526273')
    legend = [
        Line2D([], [], color=pre_color, lw=1.9, label='版图前（原理图 OA）'),
        Line2D([], [], color=post_color, lw=1.5, linestyle=(0, (4.8, 2.2)),
               label='版图后（Calibre xRC）'),
    ]
    fig.legend(handles=legend, prop=chinese.copy(), ncol=2, loc='upper right',
               bbox_to_anchor=(0.975, 0.910), borderaxespad=0)
    bars = [
        ('低频增益', 'dB', 'gain_db', 1.0, 3),
        ('单位增益带宽', 'MHz', 'ugb_hz', 1e-6, 3),
        ('单位增益相位裕度', '°', 'phase_margin_deg', 1.0, 3),
        ('电源电流', 'µA', 'idd_a', 1e6, 3),
        ('输出直流电压', 'V', 'vout_v', 1.0, 4),
    ]
    for index, (label, unit, key, factor, decimals) in enumerate(bars):
        ax = fig.add_subplot(grid[2, index])
        heights = [pre[key] * factor, post[key] * factor]
        ax.bar([0, 1], heights, width=0.66, color=[pre_color, post_color])
        ax.set_ylim(0, max(heights) * 1.35)
        ax.set_xlim(-0.52, 1.52)
        ax.set_title(f'{label} ({unit})', fontproperties=chinese, fontsize=9, pad=7)
        ax.spines['left'].set_visible(False)
        ax.set_yticks([])
        ax.set_xticks([0, 1], ['前', '后'], fontproperties=chinese)
        ax.tick_params(axis='x', length=0, pad=4)
        for x, height in enumerate(heights):
            ax.annotate(f'{height:.{decimals}f}', (x, height), (0, 3),
                        textcoords='offset points', ha='center', va='bottom', fontsize=8)

    pex = values['post']['parasitics']
    fig.text(0.086, 0.039,
             f'提取寄生元件：{pex["resistors"]} 个电阻，{pex["capacitors"]} 个电容',
             fontproperties=chinese, fontsize=8, color='#526273')
    fig.savefig(args.output, dpi=300)
    if args.qa_pdf:
        fig.savefig(args.qa_pdf)
    if args.qa_svg:
        fig.savefig(args.qa_svg)
    plt.close(fig)


if __name__ == '__main__':
    main()
