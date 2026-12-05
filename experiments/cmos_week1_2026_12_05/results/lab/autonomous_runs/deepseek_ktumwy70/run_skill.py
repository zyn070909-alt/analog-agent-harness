#!/usr/bin/env python3
import argparse, json, subprocess, sys
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument('script', type=Path)
p.add_argument('--timeout', type=int, default=90)
a=p.parse_args()
script=a.script.resolve()
if not script.is_file():
    sys.exit('SKILL script missing')
marker=script.with_suffix(script.suffix+'.load_ok')
if marker.exists(): marker.unlink()
wrapper=script.with_suffix(script.suffix+'.guard.il')
# The generated script must save/close its candidate but not call exit().
wrapper.write_text('let((ok fp)\n ok=errset(load('+json.dumps(str(script))+') t)\n when(ok\n fp=outfile('+json.dumps(str(marker))+')\n fprintf(fp "loaded\\n")\n close(fp)\n )\n)\nexit()\n')
log=script.with_suffix(script.suffix+'.console.log')
try:
    with log.open('w') as f:
        run=subprocess.run(['/opt/cadence/IC231/tools/dfII/bin/virtuoso',
            '-nograph','-restore',str(wrapper)], cwd='/home/project/SMIC110MMRF/ZYN',
            stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.STDOUT,
            timeout=min(240,max(10,a.timeout)))
    code=run.returncode
except subprocess.TimeoutExpired:
    code=124
with log.open('rb') as f:
    f.seek(max(0,log.stat().st_size-12000))
    print(f.read().decode(errors='replace'))
print('guard_load_ok:',marker.exists(),'returncode:',code,'log:',log)
# This verifies loading only, never DRC/LVS or saved-design correctness.
sys.exit(0 if code==0 and marker.exists() else 1)
