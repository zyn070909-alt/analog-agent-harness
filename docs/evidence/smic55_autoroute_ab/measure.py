"""Recompute the A/B score and Spectre results from archived receipts and PSF."""
import csv
import json
import runpy
import re
import sys
from pathlib import Path


def compare_routes(params, route, hints):
    """Use the same evaluation hints for both completed layouts."""
    pitch = params['pitch_um']
    ox, oy = params['origin_x_um'], params['origin_y_um']
    layer_cost = params.get('layer_weights', [0.0, 0.15])
    points = {}
    placement = {}
    weighted_score = unit_score = 0.0
    for net in route['nets']:
        name = net['name']
        nodes = points[name] = set()
        cost = 4.0 * net['vias']
        for s in net['segments']:
            x, y, u, v = (s[k] for k in ('x1_um','y1_um','x2_um','y2_um'))
            layer = s['layer']
            cost += (abs(x-u) + abs(y-v)) * (1.0 + layer_cost[layer])
            a, b, c, d = (x-ox)/pitch, (y-oy)/pitch, (u-ox)/pitch, (v-oy)/pitch
            if all(abs(i - round(i)) < 1e-8 for i in (a,b,c,d)):
                lo_x, hi_x = sorted((round(a),round(c)))
                lo_y, hi_y = sorted((round(b),round(d)))
                nodes.update((i,j,layer) for i in range(lo_x,hi_x+1) for j in range(lo_y,hi_y+1))
        for s in net['via_points']:
            x = round((s['x_um']-ox)/pitch)
            y = round((s['y_um']-oy)/pitch)
            nodes.update((x,y,s[key]) for key in ('from_layer','to_layer'))
        for node in nodes:
            assert node not in placement
            placement[node] = name
        weighted_score += cost * hints['net_weights'].get(name, 1.0)
        unit_score += cost

    for label in [p for p in params['smic55']['ports']]:
        p = label['pin']
        assert placement[p['x'],p['y'],p['layer']] == label['net']
    sensitive = set(hints['sensitive_nets'])
    adjacency = sum((other := placement.get((x+dx,y+dy,layer))) is not None
                    and name != other and (name in sensitive or other in sensitive)
                    for (x,y,layer), name in placement.items() for dx,dy in ((1,0),(0,1)))
    axis_twice = round(params.get('symmetry_axis_x', (params['grid_width']-1)/2)*2)
    mismatch = sum(len({(axis_twice-x,y,l) for x,y,l in points[a]} ^ points[b])*pitch
                   for a,b in hints['symmetry_pairs'])
    return dict(crosstalk_adjacencies=adjacency, symmetry_mismatch_um=mismatch,
                parasitic_cost_gnn_weights=weighted_score, parasitic_cost_unit_weights=unit_score)


def main(root):
    # Reuse the exact PSF gain, current and phase extraction from the preceding run.
    measure = runpy.run_path(str(root.parent / 'smic55_opamp_pex/measure.py'))['measure']
    read = lambda name: json.loads((root / name).read_text())
    hints = read('gnn.json')['router_hints']
    metrics, responses = {}, {}
    for mode in ('std', 'gnn'):
        route, params, calibre = (read(f'{mode}-{n}.json') for n in ('route','route-input','calibre'))
        assert route['ok'] and route['routed_count'] == 8 and calibre['ok']
        common = compare_routes(params, route, hints)
        expected = common['parasitic_cost_gnn_weights' if mode == 'gnn' else 'parasitic_cost_unit_weights']
        assert abs(expected - route['metrics']['parasitic_cost_score']) < 1e-8
        if mode == 'gnn':
            for key in ('crosstalk_adjacencies','symmetry_mismatch_um'):
                assert common[key] == route['metrics'][key]
        lvs = (root / f'{mode}-calibre/lvs/lvs.report').read_text()
        comp = lvs.rsplit('Nets:', 2)[-1].split('Ports:', 1)[0]
        assert re.search(r'Ports:\s+6\s+6\s+0\s+0', lvs)
        assert re.search(r'Nets:\s+8\s+8\s+0\s+0', lvs)
        assert re.search(r'Instances:\s+4\s+4\s+0\s+0\s+MN\(n12ll\)', comp)
        assert re.search(r'\b2\s+2\s+0\s+0\s+MP\(p12ll\)', comp)
        bench = root / f'{mode}-spectre'
        responses[mode], dcac = measure(bench)
        raw_pex = sorted(bench.glob('*.pex.scs*'))
        assert len(raw_pex) == 3
        extracted = [kind for p in raw_pex for kind in re.findall(
            r'^\w+\s*\([^)]*\)\s*(capacitor|resistor)\b', p.read_text(), re.MULTILINE)]
        for kind in ('capacitor', 'resistor'):
            assert extracted.count(kind) == calibre['pex'][f'{kind}_count']
        metrics[mode] = dict(router=route['metrics'], common_score=common,
                             lvs=dict(result=calibre['lvs']['result'], ports=6, nets=8, devices=6),
                             pex={k: calibre['pex'][k] for k in ('resistor_count','capacitor_count')},
                             spectre=dict(low_freq_gain_db=dcac['gain_db'], ugf_mhz=dcac['ugb_hz']/1e6,
                                          phase_margin_deg=dcac['phase_margin_deg'],
                                          idd_ua=dcac['idd_a']*1e6, vout_v=dcac['vout_v'],
                                          errors=dcac['spectre_errors'], warnings=dcac['spectre_warnings']))
    with (root / 'bode.csv').open('w', newline='') as handle:
        writer = csv.writer(handle, lineterminator='\n')
        writer.writerow(['frequency_hz','std_gain_db','std_phase_deg','gnn_gain_db','gnn_phase_deg'])
        for std, gnn in zip(responses['std'], responses['gnn']):
            assert std[0] == gnn[0]
            writer.writerow([*std, *gnn[1:]])
    print(json.dumps(metrics, indent=2))


if __name__ == '__main__':
    main(Path(sys.argv[1]).resolve())
