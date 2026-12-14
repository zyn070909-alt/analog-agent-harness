"""Run the same DC and open-loop AC testbench on each Calibre xRC subcircuit."""
import concurrent.futures
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path


BENCH = """VSS (vss 0) vsource dc=0
VDD (vdd 0) vsource dc=1.2
VINP (vinp 0) vsource dc=0.7 mag=0.5
VINN (vinn 0) vsource dc=0.7 mag=0.5 phase=180
IREF (vdd ibias) isource dc=4e-5
CL (vout 0) capacitor c=1e-12
simulatorOptions options temp=27
save vdd vinp vinn ibias vout VDD:p
bias dc
openloop ac start=1e0 stop=1e10 dec=40
"""


def simulate(project, root, mode, models):
    receipt = json.loads((root / f'{mode}-calibre.json').read_text())
    assert receipt['ok'] and receipt['lvs']['result'] == 'CORRECT'
    assert receipt['pex']['extraction_lvs'] == 'CORRECT' and receipt['pex']['exit_code'] == 0
    pex = project / receipt['pex']['netlist_path']
    run = root / f'{mode}-spectre'
    run.mkdir()
    files = sorted(pex.parent.glob(pex.name + '*'))
    assert len(files) == 3
    for path in files:
        shutil.copy2(path, run / path.name)
    name = 'basic_opamp_auto_' + mode
    pins = re.search(r'(?im)^subckt\s+' + name + r'\s+\(([^)]+)\)', pex.read_text())[1].split()
    assert sorted(pins) == sorted(('vss', 'vdd', 'ibias', 'vout', 'vinp', 'vinn'))
    include = ''.join(f'include "{m["path"]}" section={m["section"]}\n' for m in models)
    (run / 'input.scs').write_text(f'simulator lang=spectre\n{include}include "{pex.name}"\n'
                                 f'XDUT ({" ".join(pins)}) {name}\n{BENCH}')
    with (run / 'console.log').open('w') as console:
        result = subprocess.run(['spectre', '-64', 'input.scs', '-format', 'psfascii',
                                 '-raw', 'psf', '+log', 'spectre.log'], cwd=run,
                                stdout=console, stderr=subprocess.STDOUT, timeout=120)
    (run / 'exit-status.txt').write_text(str(result.returncode) + '\n')
    result.check_returncode()
    summary = re.search(r'spectre completes with (\d+) errors,', (run / 'spectre.log').read_text())
    assert summary and summary[1] == '0'
    return run


if __name__ == '__main__':
    project, root = (Path(s).resolve() for s in sys.argv[1:])
    config = json.loads((project / 'ic_agent_pdk.json').read_text())
    assert config['spectre']['temp_c'] == 27.0
    with concurrent.futures.ThreadPoolExecutor(2) as pool:
        jobs = [pool.submit(simulate, project, root, m, config['spectre']['model_includes'])
                for m in ('std', 'gnn')]
        for job in jobs:
            print(job.result())
