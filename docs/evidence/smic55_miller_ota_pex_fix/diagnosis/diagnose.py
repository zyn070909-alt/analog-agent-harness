"""Controlled Spectre experiments on copies of the baseline xRC deck."""
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import re
import subprocess
import sys

from measure import measure, profile

root = Path(__file__).resolve().parent
baseline = root.parent / 'miller_ota_2stage/post'
pex_files = sorted(baseline.glob('*.pex.scs*'))
deck = (baseline / 'input.scs').read_text()

def run(case, nets=(), lde=False, wp=None, wn=None, dc_save=False, remove_mom_coupling=False):
    directory = root / 'diagnosis' / case
    directory.mkdir(parents=True, exist_ok=True)
    nodes = []
    for path in pex_files:
        netlist = path.read_text()
        if path.name.endswith('.pex'):
            blocks = re.split(r'(?m)(?=^subckt PM_)', netlist)
            for index, block in enumerate(blocks):
                net = re.match(r'subckt PM_\S+%([^ ]+)', block)
                if net and net[1] in nets:
                    blocks[index] = re.sub(r'(resistor r=)([\d.eE+-]+)',
                                           lambda m: m[1] + str(float(m[2]) * 1e-5), block)
            netlist = ''.join(blocks)
        if remove_mom_coupling and path.name.endswith('.pxi'):
            netlist, removed = re.subn(
                r'(?m)^\w+\s*\(\s*(?:N_out1_\S+\s+N_vout_\S+|N_vout_\S+\s+N_out1_\S+)\s*\)\s*capacitor c=\S+\s*$',
                '', netlist)
            assert removed > 0
        if path.name.endswith('.scs'):
            devices = re.findall(r'(?m)^M\S+ \(\s*([^)]+)\)', netlist)
            nodes = sorted(set(node for device in devices for node in device.split()))
            if lde:
                netlist = re.sub(r'\b(?:ad|as|pd|ps|nrd|nrs|sa|sb|sca|scb|scc|sd)=[\d.eE+-]+', '', netlist)
            for inst, width, old in [('MP3', wp, '6.33e-05'), ('MN3', wn, '1.6e-05')]:
                if width is not None:
                    netlist, n = re.subn(r'(?m)(^'+inst+r' [\s\S]*?\bw=)'+old+r'\b',
                                          lambda m: m[1]+str(width*1e-6), netlist, count=1)
                    assert n == 1
        (directory / path.name).write_text(netlist)
    extra = ''
    if dc_save:
        extra = 'save vss ' + ' '.join('XDUT.' + node for node in nodes) + '\n'
        extra += 'save ' + ' '.join('XDUT.'+inst+':oppoint' for inst in ('MN1','MN2','MNTAIL','MNREF','MN3','MP1','MP2','MP3')) + '\n'
    (directory/'input.scs').write_text(deck.replace('bias dc\n', extra + 'bias dc\n'))
    with (directory/'console.log').open('w') as log:
        subprocess.run(['spectre','-64','input.scs','-format','psfascii','-raw','.','+log','spectre.log'],
                       cwd=directory,stdout=log,stderr=subprocess.STDOUT,timeout=80,check=True)
    metrics = measure(directory)[1]
    if dc_save:
        dc = dict(profile(directory / 'bias.dc'))
        metrics['nodes'] = {name: float(dc[name].split()[1])
                            for name in ['vdd', 'vss', 'ibias', 'vout'] + ['XDUT.'+node for node in nodes]}
        metrics['op'] = {name: float(dc[name].split()[1]) for name in dc
                         if name.rpartition(':')[2] in {'ids','gm','gds','vdsat','region','vds','vgs','vth'}}
    (directory/'metrics.json').write_text(json.dumps(metrics, indent=2)+'\n')
    return case, metrics

if __name__ == '__main__':
    all_nets = 'vdd vss ibias tail mirror out1 vout vinp vinn'.split()
    if len(sys.argv) == 1:
        cases = [('baseline', [], False, None,None,True),
                 ('rails', ['vdd','vss']), ('vdd', ['vdd']), ('vss', ['vss']),
                 ('ibias', ['ibias']), ('tail', ['tail']), ('mirror', ['mirror']),
                 ('out1', ['out1']), ('vout', ['vout']), ('rc_shorted', all_nets),
                 ('no_lde', [], True), ('rc_shorted_no_lde', all_nets, True)]
    elif sys.argv[1] == 'coupling':
        cases = [('rc_shorted_no_lde_no_coupling', all_nets, True, None, None, False, True)]
    else:
        cases = [(f'wp{wp}_wn{wn}', [], False, float(wp), float(wn)) for wp,wn in
                 (arg.split(',') for arg in sys.argv[1:])]
    with ThreadPoolExecutor(max_workers=4) as pool:
        for case, result in pool.map(lambda args: run(*args), cases):
            print(case, *(f'{result[key]:.9g}' for key in ('vout_v','gain_db','ugb_hz','phase_margin_deg')), flush=True)
