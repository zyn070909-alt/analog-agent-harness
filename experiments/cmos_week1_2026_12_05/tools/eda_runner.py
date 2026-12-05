"""Run DRC/LVS using an existing, verified Calibre wrapper in isolated runs."""
import argparse
from datetime import datetime
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def replace(text, key, value, required=True):
    pattern=r'(?im)^[ \t]*'+re.escape(key)+r'[ \t]+[^\n]*'
    text,n=re.subn(pattern,lambda _:key+' '+value,text)
    if n>1 or (required and n!=1):
        raise ValueError('Expected one '+key+', found '+str(n))
    return text if n else text+'\n'+key+' '+value+'\n'

def classify(mode, code, report):
    if mode=='drc':
        m=re.search(r'TOTAL DRC Results Generated:\s*(\d+)\s*\((\d+)\)',report)
        if code!=0 or not m:
            return {'execution_ok':False,'verification':'unknown'}
        counts=[int(x) for x in m.groups()]
        rules={}
        for name,count in re.findall(r'RULECHECK\s+(\S+)\s+\.+\s+TOTAL Result Count\s*=\s*(\d+)',report):
            rules.setdefault(name,int(count))
        return {'execution_ok':True,'verification':'pass' if counts==[0,0] else 'fail',
                'result_count':counts[0],'flat_result_count':counts[1],
                'violations_by_rule':{k:v for k,v in rules.items() if v}}
    status='unknown'
    # Restrict recognition to the comparison banner, not unrelated occurrences.
    for word,value in [('NOT COMPARED','not_compared'),('INCORRECT','mismatch'),('CORRECT','pass')]:
        if re.search(r'#\s*'+word+r'\s*#',report):
            status=value
            break
    return {'execution_ok':code==0 and status!='unknown','verification':status,
            'errors':re.findall(r'(?im)^\s*Error:\s*(.+)',report)}

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('mode',choices=['drc','lvs'])
    p.add_argument('--gds',required=True,type=Path)
    p.add_argument('--deck',required=True,type=Path)
    p.add_argument('--source',type=Path)
    p.add_argument('--top',default='inv_yn_day2')
    p.add_argument('--output',type=Path,default=Path('eda_runs'))
    p.add_argument('--calibre',default='calibre')
    p.add_argument('--timeout',type=int,default=180)
    a=p.parse_args()
    if a.mode=='lvs' and not a.source:
        p.error('LVS requires --source CDL from the schematic')
    exe=shutil.which(a.calibre)
    if not exe:
        p.error('Calibre executable not found')
    gds,deck=a.gds.resolve(strict=True),a.deck.resolve(strict=True)
    source=a.source.resolve(strict=True) if a.source else None
    a.output.mkdir(parents=True,exist_ok=True)
    run=Path(tempfile.mkdtemp(prefix=a.mode+'_',dir=str(a.output.resolve())))
    shutil.copy2(str(gds),str(run/'input.gds'))
    shutil.copy2(str(deck),str(run/'original.deck'))
    text=deck.read_text()
    # Preserve location of relative include files when relocating the wrapper.
    def include(m):
        path=Path(m.group(1))
        if not path.is_absolute():
            path=(deck.parent/path).resolve()
        return 'INCLUDE "'+str(path)+'"'
    text=re.sub(r'(?im)^[ \t]*INCLUDE[ \t]+"([^"]+)"',include,text)
    text=replace(text,'LAYOUT PATH','"'+str(run/'input.gds')+'"')
    text=replace(text,'LAYOUT PRIMARY','"'+a.top+'"')
    if a.mode=='drc':
        text=replace(text,'DRC RESULTS DATABASE','"'+str(run/'drc.results')+'" ASCII')
        text=replace(text,'DRC SUMMARY REPORT','"'+str(run/'drc.summary')+'" REPLACE HIER')
        report=run/'drc.summary'
    else:
        shutil.copy2(str(source),str(run/'source.cdl'))
        text=replace(text,'SOURCE PATH','"'+str(run/'source.cdl')+'"')
        text=replace(text,'SOURCE PRIMARY','"'+a.top+'"')
        text=replace(text,'LVS REPORT','"'+str(run/'lvs.report')+'"',False)
        text=replace(text,'MASK SVDB DIRECTORY','"'+str(run/'svdb')+'" QUERY',False)
        report=run/'lvs.report'
    wrapper=run/('run.'+a.mode)
    wrapper.write_text(text)
    command=[exe,'-'+a.mode,'-hier',str(wrapper)]
    receipt={'mode':a.mode,'top':a.top,'started_at':datetime.now().astimezone().isoformat(),
             'run_directory':str(run),'command':command,'gds_sha256':digest(run/'input.gds'),
             'original_deck_sha256':digest(run/'original.deck'),'wrapper_sha256':digest(wrapper),
             'source_gds':str(gds),'source_deck':str(deck),'returncode':None}
    if source:
        receipt.update(source_cdl=str(source),source_sha256=digest(run/'source.cdl'))
    with (run/'run.log').open('w') as log:
        try:
            proc=subprocess.run(command,cwd=str(run),stdout=log,stderr=subprocess.STDOUT,timeout=a.timeout)
            receipt['returncode']=proc.returncode
        except Exception as exc:
            receipt['error']=str(exc)
    report_text=report.read_text(errors='replace') if report.exists() else ''
    receipt.update(classify(a.mode,receipt['returncode'],report_text))
    receipt['finished_at']=datetime.now().astimezone().isoformat()
    (run/'result.json').write_text(json.dumps(receipt,ensure_ascii=False,indent=2))
    print(json.dumps(receipt,ensure_ascii=False,indent=2))
    if not receipt['execution_ok']:
        print('\n'.join((run/'run.log').read_text(errors='replace').splitlines()[-35:]))
    return 0 if receipt['execution_ok'] else 1

if __name__=='__main__':
    raise SystemExit(main())
