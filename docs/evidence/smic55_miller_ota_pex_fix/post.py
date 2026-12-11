"""Simulate the actual Calibre extraction under the original testbench."""
import json
from pathlib import Path
import re
import shutil
import subprocess

from measure import measure, profile

root = Path(__file__).resolve().parent
before = root.parent / 'miller_ota_2stage'
cell = root.name
receipt = json.loads((root/'calibre.json').read_text())['detail']['receipt']['result']
assert receipt['lvs']['result'] == receipt['pex']['extraction_lvs'] == 'CORRECT'
assert receipt['pex']['exit_code'] == 0
pex = root.parent / receipt['pex']['netlist_path']
run = root/'post'
run.mkdir(exist_ok=True)
files = sorted(pex.parent.glob(pex.name+'*'))
assert len(files) == 3
for path in files:
    shutil.copy2(path, run/path.name)
netlist = pex.read_text()
physical_ports = re.search(r'(?im)^subckt\s+'+cell+r'\s*\(([^)]+)\)', netlist)[1].split()
assert sorted(physical_ports) == sorted('vinp vinn ibias vout vdd vss'.split())
deck = (before/'post/input.scs').read_text().replace('miller_ota_2stage', cell)
deck = re.sub(r'(?m)^XDUT .*', f'XDUT ({" ".join(physical_ports)}) {cell}', deck)
nodes = sorted({node for device in re.findall(r'(?m)^M\S+ \(\s*([^)]+)\)', netlist)
                for node in device.split()})
extra = 'save vss ' + ' '.join('XDUT.' + node for node in nodes) + '\n'
extra += 'save ' + ' '.join('XDUT.'+inst+':oppoint' for inst in ('MN1','MN2','MNTAIL','MNREF','MN3','MP1','MP2','MP3')) + '\n'
(run/'input.scs').write_text(deck.replace('bias dc\n', extra + 'bias dc\n'))
with (run/'console.log').open('w') as log:
    subprocess.run(['spectre','-64','input.scs','-format','psfascii','-raw','.','+log','spectre.log'],
                   cwd=run,stdout=log,stderr=subprocess.STDOUT,timeout=80,check=True)
result = measure(run)[1]
for component in ('r', 'c'):
    result['parasitic_' + component] = receipt['pex'][{'r':'resistor_count','c':'capacitor_count'}[component]]
(run/'metrics.json').write_text(json.dumps(result, indent=2)+'\n')
dc = dict(profile(run/'bias.dc'))
(run/'terminal-voltages.json').write_text(json.dumps({
    name: float(dc[name].split()[1]) for name in ['vdd','vss','ibias','vout'] + ['XDUT.'+node for node in nodes]
}, indent=2)+'\n')
print(json.dumps(result))
