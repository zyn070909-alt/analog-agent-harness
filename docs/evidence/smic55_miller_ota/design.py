import json
import pathlib
import subprocess
import sys

from measure import measure

root = pathlib.Path(__file__).resolve().parent
name = 'miller_ota_2stage'
ports = 'vinp vinn ibias out1 vout vdd vss'
config = json.loads((root.parent/'ic_agent_pdk.json').read_text())
models = ''.join(f'include "{item["path"]}" section={item["section"]}\n'
                 for item in config['spectre']['model_includes'])

def devices(wp, wn, lp=.5, ln=.5):
    return [
        ('MN1', 'mirror vinn tail vss', 'n12ll', 19.685, .91),
        ('MN2', 'out1 vinp tail vss', 'n12ll', 19.685, .91),
        ('MP1', 'mirror mirror vdd vdd', 'p12ll', 21.87, .91),
        ('MP2', 'out1 mirror vdd vdd', 'p12ll', 21.87, .91),
        ('MNTAIL', 'tail ibias vss vss', 'n12ll', 8., .5),
        ('MNREF', 'ibias ibias vss vss', 'n12ll', 8., .5),
        ('MP3', 'vout out1 vdd vdd', 'p12ll', wp, lp),
        ('MN3', 'vout ibias vss vss', 'n12ll', wn, ln),
    ]

def netlists(parts):
    pre = f'subckt {name} ({ports})\n'
    cdl = f'* SMIC55 two-stage Miller OTA\n.SUBCKT {name} {ports}\n'
    for inst, nodes, model, w, l in parts:
        pre += f'{inst} ({nodes}) {model} w={w}u l={l}u m=1 nf=1\n'
        cdl += f'{inst} {nodes} {model} W={w}u L={l}u M=1\n'
    return pre + f'ends {name}\n', cdl + f'.ENDS {name}\n'

def bench(cap, rz, pin_order=ports):
    cc = (f'RZ (out1 miller) resistor r={rz}\nCC (miller vout) capacitor c={cap}p\n'
          if rz else f'CC (out1 vout) capacitor c={cap}p\n')
    return f'''XDUT ({pin_order}) {name}
VSS (vss 0) vsource dc=0
VDD (vdd 0) vsource dc=1.2
VINP (vinp 0) vsource dc=0.7 mag=0.5
VINN (vinn 0) vsource dc=0.7 mag=0.5 phase=180
IREF (vdd ibias) isource dc=40u
CL (vout 0) capacitor c=1p
{cc}simulatorOptions options temp=27 reltol=1e-6 vabstol=1e-8 iabstol=1e-13
save vdd vinp vinn ibias out1 vout VDD:p
bias dc
openloop ac start=1 stop=1e10 dec=40
'''

def simulate(directory, circuit, stimulus):
    directory.mkdir(parents=True, exist_ok=True)
    (directory/'input.scs').write_text('simulator lang=spectre\n'+models+circuit+stimulus)
    with (directory/'console.log').open('w') as log:
        subprocess.run(['spectre', '-64', 'input.scs', '-format', 'psfascii', '-raw', '.', '+log',
                        'spectre.log'], cwd=directory, stdout=log, stderr=subprocess.STDOUT,
                       timeout=80, check=True)
    return measure(directory)[1]

if __name__ == '__main__':
    w_p, w_n, l_p, l_n, cc, rz = map(float, sys.argv[2:])
    pre, cdl = netlists(devices(w_p,w_n,l_p,l_n))
    case = root/sys.argv[1]
    result = simulate(case, pre, bench(cc, rz))
    (case/'metrics.json').write_text(json.dumps(result, indent=2)+'\n')
    (case/'source.cdl').write_text(cdl)
    print(json.dumps(result))
