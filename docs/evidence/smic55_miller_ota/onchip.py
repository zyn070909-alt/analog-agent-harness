import json
import re
import shutil
import sys

from design import bench, config, devices, name, netlists, root, simulate

W_P = 63.3
W_N = 16.
CAP_PARAMS = 'lf=40u nf=135 bm=1 tm=4 mr=1 mismod_mom=1'
mom_include = f'include "{config["spectre"]["model_includes"][0]["path"]}" section=mom_tt\n'
ports = 'vinp vinn ibias vout vdd vss'

def stimulus(pin_order):
    return bench(1, 0, pin_order).replace('CC (out1 vout) capacitor c=1p\n', '').replace('ibias out1 vout VDD:p', 'ibias vout VDD:p')

def pre():
    core, cdl = netlists(devices(W_P, W_N))
    core = core.replace('ibias out1 vout', 'ibias vout').replace(f'ends {name}', f'CC (out1 vout) mom_2t_ckt {CAP_PARAMS}\nends {name}')
    cdl = cdl.replace('ibias out1 vout','ibias vout')
    cdl = cdl.replace(f'.ENDS {name}', f'XCC out1 vout mom_2t_ckt {CAP_PARAMS}\n.ENDS {name}')
    cdl = '.SUBCKT mom_2t_ckt PLUS MINUS\n.ENDS mom_2t_ckt\n' + cdl
    result = simulate(root/'pre', mom_include+core, stimulus(ports))
    assert result['gain_db'] >= 60 and result['ugb_hz'] >= 20e6
    assert result['phase_margin_deg'] >= 55 and .45 <= result['vout_v'] <= .75
    (root/'source.cdl').write_text(cdl)
    return result

def post():
    receipt = json.loads((root/'calibre.json').read_text())['detail']['receipt']['result']
    assert receipt['lvs']['result'] == receipt['pex']['extraction_lvs'] == 'CORRECT'
    assert receipt['pex']['exit_code'] == 0
    pex = root.parent/receipt['pex']['netlist_path']
    run = root/'post'
    run.mkdir(exist_ok=True)
    files = sorted(pex.parent.glob(pex.name+'*'))
    assert len(files) == 3
    for path in files:
        shutil.copy2(path, run/path.name)
    physical_ports = re.search(r'(?im)^subckt\s+'+name+r'\s*\(([^)]+)\)', pex.read_text())[1].split()
    assert sorted(physical_ports) == sorted(ports.split())
    result = simulate(run, mom_include+f'include "{pex.name}"\n', stimulus(' '.join(physical_ports)))
    result['parasitic_r'] = receipt['pex']['resistor_count']
    result['parasitic_c'] = receipt['pex']['capacitor_count']
    return result

case = sys.argv[1]
result = {'pre': pre, 'post': post}[case]()
(root/case/'metrics.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result))
