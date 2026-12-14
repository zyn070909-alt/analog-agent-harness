set -eu
cd /home/RFRL39/smic55_opamp_test/miller_ota_2stage_pex_fix
export DISPLAY=:56
export MILLER_IC_AGENT="$PWD/../miller_ota_2stage/build/target/debug/ic-agent"
python3 candidate.py "$@"
do_tool() {
  python3 dispatch.py "$1" "$2-input.json" "$2.json"
  python3 - "$2.json" <<'PY'
import json, sys
r = json.load(open(sys.argv[1]))['detail']['receipt']
assert r['status'] == 'ok' and r['result'].get('ok', True), r['result']
PY
}
do_tool virtuoso_eval_skill place
do_tool gnn_analyze_netlist gnn
do_tool virtuoso_extract_pins pins
python3 geometry.py
do_tool analog_route_layout route-tool
mv route-tool.json route.json
python3 - <<'PY'
from pathlib import Path
import json
r = json.loads(Path('route.json').read_text())['detail']['receipt']['result']
assert r['routed_count'] == 9 and not r['failed_nets'], r['metrics']
Path('generated.il').write_text(r['skill_preview'])
print(r['metrics'])
PY
do_tool virtuoso_eval_skill apply
do_tool run_calibre_flow calibre
python3 post.py
