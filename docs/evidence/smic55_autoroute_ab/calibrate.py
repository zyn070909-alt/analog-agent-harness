"""Prepare, materialize and measure a live SMIC55 router run from its receipts."""
import argparse
import json
import os
import re
import shutil
from pathlib import Path

from run_spectre import simulate


LIBRARY = 'AnalogHarnessOpamp_G1hXDs0F'
PROJECT = Path(__file__).resolve().parent.parent
WORK = Path(__file__).resolve().parent
BASE = PROJECT / 'batch2_autoroute'


def read(path):
    return json.loads(path.read_text())


def save(path, data):
    path.write_text(json.dumps(data, indent=2) + '\n')


def observation(session, sequence, tool):
    assert re.fullmatch(r'\d+-\d+-\d+', session)
    root = WORK / 'state/ic-agent/sessions' / session
    history = read(root / 'session.json')
    index = history['tool_observations'][sequence - 1]
    assert index['tool'] == tool and index['status'] == 'ok', index
    receipt = read(root / index['evidence'])
    assert receipt['status'] == 'ok'
    call = next(c for m in history['messages'] for c in m.get('tool_calls', [])
                if c['id'] == index['call_id'])
    return json.loads(call['function']['arguments']), receipt['result']


def prepare(session, sequence, mode):
    args, pins = observation(session, sequence, 'virtuoso_extract_pins')
    cell = 'basic_opamp_auto_' + mode
    assert args['library'] == LIBRARY and args['cell'] == cell
    assert pins['library'] == LIBRARY and pins['cell'] == cell and pins['view'] == 'layout'
    instances = lambda p: sorted(p['instances'], key=lambda i: i['name'])
    assert instances(pins) == instances(read(BASE / 'baseline-pins.json'))
    assert len(pins['instances']) == 6 and sum(len(i['pins']) for i in pins['instances']) == 38
    save(WORK / f'{mode}-pins.json', pins)
    # The saved geometry was built from these same 38 transformed shapes and CDL.
    shutil.copyfile(BASE / 'gnn-route-input.json', WORK / f'{mode}-geometry.json')
    source = (PROJECT / 'calibre_ota_pex_run/source.cdl').read_text()
    cdl, count = re.subn(r'(?im)^(\.(?:SUBCKT|ENDS)\s+)basic_opamp\b', rf'\g<1>{cell}', source)
    assert count == 2
    (WORK / f'{cell}.cdl').write_text(cdl)
    print(json.dumps({'instances': 6, 'pin_shapes': 38, 'matches_reference': True,
                      'geometry': f'{WORK.name}/{mode}-geometry.json',
                      'source_cdl': f'{WORK.name}/{cell}.cdl'}))


def stage(session, sequence, mode):
    args, route = observation(session, sequence, 'analog_route_layout')
    assert route['ok'] and route['routed_count'] == 8
    cell = 'basic_opamp_auto_' + mode
    source = str(WORK / f'{mode}-geometry.json')
    assert (PROJECT / args.pop('input_file')).resolve() == Path(source)
    params = read(Path(source))
    params.update(args)
    original = read(BASE / 'gnn-route-input.json')
    assert params['smic55'] == original['smic55']
    for key in ('symmetry_pairs', 'sensitive_nets'):
        assert params[key] == original[key]
    assert params.get('crosstalk_penalty', 3.0) > 0
    assert params['mode'] == 'analog_aware' and params['emit_skill']
    save(WORK / f'{mode}-route-input.json', params)
    save(WORK / f'{mode}-route.json', route)
    skill = WORK / f'{cell}.generated.il'
    skill.write_text(route['skill_preview'])
    readback = WORK / f'{mode}-oa-readback.txt'
    wrapper = WORK / f'{cell}.apply.il'
    identity = f'"{LIBRARY}" "{cell}" "layout"'
    wrapper.write_text(f'''load({json.dumps(str(skill))})
let((cv)
 cv=dbOpenCellViewByType({identity} "maskLayout" "a")
 unless(cv error("Cannot open candidate"))
 unwindProtect(
  progn(
   unless(length(cv~>instances)==6 && null(cv~>shapes) && null(cv~>vias)
    error("Expected a fresh six-device candidate"))
   icAgentDrawAnalogRoute(cv)
   unless(dbSave(cv) error("dbSave failed")))
  dbClose(cv))
)
let((cv f pa)
 cv=dbOpenCellViewByType({identity} "" "r")
 unless(cv error("Cannot reopen candidate"))
 unwindProtect(
  progn(
   f=outfile({json.dumps(str(readback))})
   fprintf(f "CELL %s INSTANCES %d NETS %d SHAPES %d VIAS %d LABELS %L PORTS %L\\n"
    cv~>cellName length(cv~>instances) length(cv~>nets) length(cv~>shapes) length(cv~>vias)
    setof(sh cv~>shapes sh~>objType=="label")~>theLabel cv~>terminals~>name)
   foreach(inst cv~>instances
    pa=inst~>master~>parameters~>value
    fprintf(f "INSTANCE %s %s %s %L %L\\n" inst~>name inst~>cellName inst~>orient inst~>xy
     foreach(mapcar p setof(p pa member(p~>name list("l" "fw" "fingers"))) list(p~>name p~>value)))
   )
   foreach(v cv~>vias fprintf(f "VIA %s %L\\n" v~>viaHeader~>viaDefName v~>origin))
   close(f))
  dbClose(cv))
 t
)
''')
    verify = dict(library=LIBRARY, cell=cell, view='layout')
    print(json.dumps({'metrics': route['metrics'], 'skill_args': {
        'skill_code': f'load("{wrapper}")', 'verify_cellview': verify}}))


def spectre(session, sequence, mode):
    args, calibre = observation(session, sequence, 'run_calibre_flow')
    assert args['library'] == LIBRARY and args['cell'] == 'basic_opamp_auto_' + mode
    save(WORK / f'{mode}-calibre.json', calibre)
    pdk = read(PROJECT / 'ic_agent_pdk.json')
    run = simulate(PROJECT, WORK, mode, pdk['spectre']['model_includes'])
    for name in ('bias.dc', 'openloop.ac'):
        shutil.copyfile(run / 'psf' / name, run / name)
    from spectre_measure import measure
    _, dcac = measure(run)
    print(json.dumps({'spectre': dcac, 'pex': calibre['pex'],
                      'directory': str(run)}, indent=2))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('step', choices=('prepare', 'stage', 'spectre'))
    parser.add_argument('session')
    parser.add_argument('sequence', type=int)
    parser.add_argument('mode', choices=('pex_cal', 'pex_cal_i2', 'pex_cal_i3'))
    a = parser.parse_args()
    assert a.sequence >= 1 and os.environ.get('DISPLAY') == ':56'
    globals()[a.step](a.session, a.sequence, a.mode)
