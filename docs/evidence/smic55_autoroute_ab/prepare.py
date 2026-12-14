"""Join the pin extraction receipt to the six-device source CDL for both router modes."""
import json
import re
import sys
from collections import defaultdict
from pathlib import Path


def main(root, cdl_path):
    def read(name):
        return json.loads((root / name).read_text())

    def save(name, data):
        (root / name).write_text(json.dumps(data, indent=2) + '\n')

    std, gnn, baseline = (read(name) for name in (
        'std-pins.json', 'gnn-pins.json', 'baseline-pins.json'))
    instances = lambda d: sorted(d['instances'], key=lambda i: i['name'])
    assert instances(std) == instances(gnn) == instances(baseline)
    assert len(instances(std)) == 6 and sum(len(i['pins']) for i in instances(std)) == 38
    source = cdl_path.read_text()
    devices = {line.split()[0].upper(): dict(zip('DGSB', line.split()[1:5]))
               for line in source.splitlines() if re.match(r'^M\w+\s', line)}
    order = ['vdd', 'vss', 'mirror', 'vout', 'vinp', 'vinn', 'tail', 'ibias']
    assert set(order) == {n for dev in devices.values() for n in dev.values()}
    terminals = []
    for instance in instances(std):
        pins = defaultdict(list)
        for shape in instance['pins']:
            pins[shape['terminal']].append({k: shape[k] for k in ('layer', 'bbox_um')})
        for terminal, shapes in sorted(pins.items()):
            terminals.append(dict(net=devices[instance['name']][terminal],
                                  instance=instance['name'], terminal=terminal, shapes=shapes))
    ox, oy, pitch = -5.0, -4.0, 0.5
    anchors = {'vdd': (0, 61), 'vss': (0, -2.5), 'vout': (3.5, 33.5),
               'vinp': (-3.5, 10.5), 'vinn': (3.5, 10.5), 'ibias': (-3, -1.5)}
    nwell_shapes = [s['bbox_um'] for t in terminals if t['terminal'] == 'B'
                    for s in t['shapes'] if s['layer'] == 'NW']
    well = [min(r[0] for r in nwell_shapes), min(r[1] for r in nwell_shapes),
            max(r[2] for r in nwell_shapes), round(max(r[3] for r in nwell_shapes) + .17, 3)]
    ports = [dict(net=n, pin=dict(x=round((x-ox)/pitch), y=round((y-oy)/pitch), layer=1),
                  direction=('input_output' if n in ('vdd', 'vss') else
                             'output' if n == 'vout' else 'input'))
             for n, (x, y) in anchors.items()]
    taps = [dict(net='vdd', at_um=[0, round(well[3] - .65, 3)], nwell_bbox_um=well),
            dict(net='vss', at_um=[0, -.5])]
    common = dict(grid_width=21, grid_height=135, origin_x_um=ox, origin_y_um=oy,
                  pitch_um=pitch, width_um=.18, emit_skill=True,
                  nets=[dict(name=n, pins=[]) for n in order],
                  smic55=dict(terminals=terminals, ports=ports, taps=taps))
    hints = read('gnn.json')['router_hints']
    assert set(hints) == {'symmetry_pairs', 'net_weights', 'sensitive_nets'}
    for name, suffix, extra in [('standard_astar', 'std', {}), ('analog_aware', 'gnn', hints)]:
        save(f'{suffix}-route-input.json', dict(common, mode=name, **extra))
        cell = f'basic_opamp_auto_{suffix}'
        (root / f'{cell}.cdl').write_text(re.sub(
            r'(?im)^(\.(?:SUBCKT|ENDS)\s+)basic_opamp\b', rf'\g<1>{cell}', source))


if __name__ == '__main__':
    main(Path(sys.argv[1]), Path(sys.argv[2]))
