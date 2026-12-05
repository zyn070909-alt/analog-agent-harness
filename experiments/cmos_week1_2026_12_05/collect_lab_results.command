#!/bin/bash
# Run on the user's Mac; copy project-owned evidence, not the foundry installation.
set -euo pipefail
ssh RFRL39@10.161.120.118 '/home/RFRL39/.venvs/oa-git/bin/python -' <<'PY'
from pathlib import Path
import hashlib, json, re, zipfile
base=Path('/home/project/SMIC110MMRF/ZYN')
target=base/'github_lab_results.zip'
folders=['inv_fixed_KMHIBp','pex_inv_hx2gnw9p','finish_mpmmmlfy',
         'autonomous_runs','week1_harness/oa_compare',
         'week1_harness/vco_demo_generated','completion_tools/analog_completion_tools']
allowed={'.py','.il','.ocn','.scs','.cdl','.gds','.csv','.json','.yaml','.yml',
         '.md','.txt','.log','.report','.summary','.svg','.dist','.pex','.pxi'}
skip_names={'state.json','original.deck','original_deck','binding.json','models.scs','placeholder.scs'}
skip_parts={'__pycache__','.git','psf','svdb','checks','drc'}
manifest={'included':[], 'skipped':[], 'notes':[
    'Project-owned files only. Foundry decks, model libraries, PSF/SVDB binaries are not bundled.',
    'Full model transcripts and tool stdout can embed foundry rules; replaced by session summaries.',
    'This archive may include failed candidates; use report status, not filenames, to determine qualification.']}
def clean(text):
    text=re.sub(r'(?i)(-lmtoken\s+)\S+',r'\1[REDACTED]',text)
    text=re.sub(r'(?i)(Bearer\s+)\S+',r'\1[REDACTED]',text)
    return re.sub(r'(?i)((?:api[_-]?key|access[_-]?token|password)\s*[=:]\s*["\']?)[^\s"\']+',r'\1[REDACTED]',text)
with zipfile.ZipFile(target,'w',zipfile.ZIP_DEFLATED) as z:
    # Explicit summary/verification files are collected even inside checks/ and drc/.
    candidates=[]
    for name in folders:
        folder=base/name
        if not folder.exists():
            manifest['skipped'].append({'path':name,'reason':'missing'})
            continue
        candidates.extend(p for p in folder.rglob('*') if p.is_file() and not p.is_symlink())
    for p in sorted(set(candidates)):
        rel=p.relative_to(base)
        if p.name=='github_lab_results.zip' or p.name=='analog_project_results.zip': continue
        is_report=p.name in ('lvs.report','lvs.rep','drc.summary','result.json','metrics.json','qualification.json')
        reason=None
        if p.name in skip_names or p.name.startswith('context_archive_') or p.name.startswith('state.before_'):
            reason='configuration or raw transcript'
        elif p.name.startswith('tool_') and p.suffix=='.log': reason='may contain foundry rule text'
        elif any(part in skip_parts for part in rel.parts) and not is_report: reason='generated database or excluded directory'
        elif p.suffix.lower() not in allowed: reason='unselected file type'
        elif p.stat().st_size>10_000_000: reason='larger than 10MB'
        if reason:
            manifest['skipped'].append({'path':str(rel),'reason':reason}); continue
        raw=p.read_bytes()
        if p.suffix.lower()!='.gds':
            try: raw=clean(raw.decode('utf-8')).encode('utf-8')
            except UnicodeDecodeError:
                manifest['skipped'].append({'path':str(rel),'reason':'non-UTF8'}); continue
        z.writestr(str(rel),raw)
        manifest['included'].append({'path':str(rel),'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest()})
    for p in sorted((base/'autonomous_runs').glob('*/state.json')):
        state=json.loads(p.read_text())
        summary={k:state.get(k) for k in ('status','steps','model','qualification','final','tool_ledger')}
        z.writestr(str(p.parent.relative_to(base)/'session_summary.json'),clean(json.dumps(summary,ensure_ascii=False,indent=2)))
    z.writestr('collection_manifest.json',json.dumps(manifest,ensure_ascii=False,indent=2))
print('Archive:',target,'files:',len(manifest['included']),'bytes:',target.stat().st_size)
PY
scp RFRL39@10.161.120.118:/home/project/SMIC110MMRF/ZYN/github_lab_results.zip "$HOME/Downloads/github_lab_results.zip"
echo '采集完成：请将 Downloads/github_lab_results.zip 上传到当前对话，继续补入GitHub。'
