"""Generate the fresh OA placement and source CDL from shared design parameters."""
import json
from pathlib import Path
import re
import sys

root = Path(__file__).resolve().parent
before = root.parent / 'miller_ota_2stage'
cell = root.name
wp, wn, nf = sys.argv[1:4]
lp, ln = sys.argv[4:6]
source = (before/'source.cdl').read_text().replace(before.name, cell)
for inst, width, length in [('MP3', wp, lp), ('MN3', wn, ln)]:
    source = re.sub(r'(?m)^('+inst+r' .* W=)\S+ L=\S+', rf'\g<1>{width}u L={length}u', source)
source = re.sub(r'\bnf=135\b', f'nf={nf}', source)
(root/'source.cdl').write_text(source)
place = (before/'place.il').read_text().replace(before.name, cell)
place = place.replace('"R0" 63.3 0.5', f'"R0" {wp} {lp}')
place = place.replace('"n12ll" 57.0 18.0 "MY" 16.0 0.5', f'"n12ll" 57.0 18.0 "MY" {wn} {ln}')
place = place.replace('"float" 135.0', f'"float" {float(nf)}')
if 'replace-candidate' in sys.argv[6:]:
    # Only the designated new cell is eligible for resizing. Rebuild routing
    # from the new placement instead of changing previously generated geometry.
    assert cell == 'miller_ota_2stage_pex_fix'
    place = place.replace(
        f' when(ddGetObj(lib "{cell}" "layout") error("Target layout exists"))',
        f' unless(ddGetObj(lib "{cell}" "layout") error("Expected the candidate layout"))')
    place = place.replace(' "maskLayout" "w")', ' "maskLayout" "a")')
    place = place.replace(' millerPlaceMos(cv "MP1"', ''' foreach(fig cv~>shapes dbDeleteObject(fig))
 foreach(via cv~>vias dbDeleteObject(via))
 foreach(inst cv~>instances dbDeleteObject(inst))
 foreach(net cv~>nets dbDeleteObject(net))
 millerPlaceMos(cv "MP1"''')
(root/'place.il').write_text(place)
for file in ('place-input.json', 'pins-input.json', 'apply-input.json', 'calibre-input.json',
             'gnn-input.json', 'apply.il'):
    (root/file).write_text((before/file).read_text().replace(before.name, cell))
