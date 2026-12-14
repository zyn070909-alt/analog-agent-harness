"""Save and independently reopen both generated OA candidates through the :56 Bridge."""
import json
import subprocess
import sys
from pathlib import Path


def skill_string(s):
    return json.dumps(str(s))


def apply(root, bridge):
    for suffix in ('std', 'gnn'):
        name = 'basic_opamp_auto_' + suffix
        receipt = json.loads((root / f'{suffix}-route.json').read_text())
        assert receipt['ok'] and receipt['routed_count'] == 8
        shape_script = root / f'{name}.generated.il'
        shape_script.write_text(receipt['skill_preview'])
        args = f'"AnalogHarnessOpamp_G1hXDs0F" "{name}" "layout"'
        readback = root / f'{suffix}-oa-readback.txt'
        wrapper = root / f'{name}.apply.il'
        wrapper.write_text(f'''load({skill_string(shape_script.resolve())})
let((cv)
 cv=dbOpenCellViewByType({args} "maskLayout" "a")
 unless(cv error("Cannot open candidate for append"))
 unwindProtect(
  progn(icAgentDrawAnalogRoute(cv)
   unless(dbSave(cv) error("dbSave failed")))
  dbClose(cv))
)
let((cv f pa)
 cv=dbOpenCellViewByType({args} "" "r")
 unless(cv error("Cannot reopen candidate read-only"))
 f=outfile({skill_string(readback.resolve())})
 fprintf(f "CELL %s INSTANCES %d NETS %d SHAPES %d VIAS %d LABELS %L PORTS %L\\n"
  cv~>cellName length(cv~>instances) length(cv~>nets) length(cv~>shapes) length(cv~>vias)
  setof(sh cv~>shapes sh~>objType=="label")~>theLabel cv~>terminals~>name)
 foreach(inst cv~>instances
  pa=inst~>master~>parameters~>value
  fprintf(f "INSTANCE %s %s %s %L %L\\n" inst~>name inst~>cellName inst~>orient inst~>xy
   foreach(mapcar p setof(p pa member(p~>name list("l" "fw" "fingers"))) list(p~>name p~>value)))
 )
 foreach(v cv~>vias fprintf(f "VIA %s %L\\n" v~>viaHeader~>viaDefName v~>origin))
 close(f)
 dbClose(cv)
 t
)
''')
        # This Bridge version reparses string literals on execute. Encode the
        # wrapper path as characters and let load() read the SKILL file directly.
        path = ' '.join(f'intToChar({ord(c)})' for c in str(wrapper.resolve()))
        result = subprocess.run(['python3', str(bridge), f'load(strcat({path}))'],
                                check=True, capture_output=True, text=True)
        print(name, result.stdout.strip(), flush=True)
        assert readback.is_file() and f'VIAS {receipt["metrics"]["total_vias"]} ' in readback.read_text()


if __name__ == '__main__':
    apply(Path(sys.argv[1]), Path(sys.argv[2]))
