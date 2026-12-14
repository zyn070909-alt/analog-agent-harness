"""Reproduce the comparison from the two unmodified Spectre PSF ASCII sweeps."""

import cmath
import csv
import json
import math
import re
import sys
from pathlib import Path


def profile(path):
    values = path.read_text().split('\nVALUE\n', 1)[1].rsplit('\nEND', 1)[0]
    for line in values.splitlines():
        match = re.match(r'^"([^"]+)" (.+)', line)
        if match:
            yield match.groups()


def measure(run):
    log = (run / 'spectre.log').read_text()
    summary = re.search(r'spectre completes with (\d+) errors, (\d+) warnings?, and (\d+) notices\.', log)
    assert summary and summary[1] == '0' and '23.1.0.242.isr1' in log
    dc = dict(profile(run / 'bias.dc'))
    points = []
    values = {}
    last_phase = 0.0
    for name, value in profile(run / 'openloop.ac'):
        if name == 'freq':
            frequency = float(value)
            values.clear()
        if name in {'vout', 'vinp', 'vinn'}:
            values[name] = complex(*map(float, value.strip('()').split()))
            if len(values) == 3:
                transfer = values['vout'] / (values['vinp'] - values['vinn'])
                phase = math.degrees(cmath.phase(transfer))
                phase = last_phase + (phase - last_phase + 180) % 360 - 180
                points.append((frequency, 20 * math.log10(abs(transfer)), phase))
                last_phase = phase
    assert len(points) == 401 and points[0][0] == 1 and points[-1][0] == 1e10
    assert all(left[0] < right[0] for left, right in zip(points, points[1:]))
    for left, right in zip(points, points[1:]):
        if left[1] > 0 >= right[1]:
            fraction = left[1] / (left[1] - right[1])
            unity = math.exp(math.log(left[0]) + fraction * math.log(right[0] / left[0]))
            margin = 180 + left[2] + fraction * (right[2] - left[2])
            break
    else:
        raise ValueError('No descending 0 dB crossing in {}'.format(run))
    return points, {
        'gain_db': points[0][1],
        'ugb_hz': unity,
        'phase_margin_deg': margin,
        'idd_a': -float(dc['VDD:p'].split()[1]),
        'vout_v': float(dc['vout'].split()[1]),
        'spectre_errors': int(summary[1]),
        'spectre_warnings': int(summary[2]),
        'spectre_notices': int(summary[3]),
    }


def main(root):
    metrics = {}
    responses = {}
    for case in ('pre', 'post'):
        responses[case], metrics[case] = measure(root / case)
    for case in ('pre', 'post'):
        metrics[case]['parasitics'] = {'resistors': 0, 'capacitors': 0}
    pex_files = sorted((root / 'pex').glob('basic_opamp.pex.scs*'))
    assert len(pex_files) == 3
    for path in pex_files:
        for component in re.findall(r'^\w+\s*\([^)]*\)\s*(capacitor|resistor)\b',
                                    path.read_text(), re.MULTILINE):
            metrics['post']['parasitics'][component + 's'] += 1
    assert all(metrics['post']['parasitics'].values())
    with (root / 'bode.csv').open('w', newline='') as handle:
        writer = csv.writer(handle, lineterminator='\n')
        writer.writerow(['frequency_hz', 'pre_gain_db', 'pre_phase_deg', 'post_gain_db', 'post_phase_deg'])
        for pre, post in zip(responses['pre'], responses['post']):
            assert pre[0] == post[0]
            writer.writerow([*pre, *post[1:]])
    print(json.dumps(metrics, indent=2))


if __name__ == '__main__':
    main(Path(sys.argv[1]))
