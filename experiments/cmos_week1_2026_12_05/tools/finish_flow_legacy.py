#!/usr/bin/env python3
"""Continue this user's verified inverter flow; run on the laboratory Linux."""
import argparse
import csv
from datetime import datetime
import hashlib
import json
import math
from pathlib import Path
import re
import shutil
import statistics
import subprocess
import sys
import tempfile

BASE = Path('/home/project/SMIC110MMRF/ZYN')
TOP = 'inv_fix_KMHIBp'
FIXED = BASE/'inv_fixed_KMHIBp'
REF = Path('/home/RFRL39/cmos_inv_pex/typical.7uP42S')
RULES = Path('/home/project/SMIC110MMRF/CZC/Calibre/PEX/SMIC_CalxRC_011MSRF_1233_1P5M_4Ic_1MTTc_ALPA_MIM15_V1.24_0/rulefiles/TYPICAL')
CALIBRE = '/opt/mentor/v2023.2_16.9/aoi_cal_2023.2_16.9/bin/calibre'
SPECTRE = '/opt/cadence/SPECTRE231/bin/spectre'

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def dump(p, data):
    p.write_text(json.dumps(data, ensure_ascii=False, indent=2))

def run(command, cwd, name, timeout=180):
    print('执行 '+name, flush=True)
    log=cwd/(name+'.log')
    try:
        with log.open('w') as f:
            p=subprocess.run(command,cwd=str(cwd),stdout=f,stderr=subprocess.STDOUT,timeout=timeout)
        code=p.returncode
    except Exception as e:
        raise RuntimeError(name+': '+str(e)+'; 日志 '+str(log))
    if code:
        tail='\n'.join(log.read_text(errors='replace').splitlines()[-35:])
        raise RuntimeError(name+' 退出码 '+str(code)+'\n'+tail)
    return log

def directive(text,key,value):
    text,n=re.subn(r'(?im)^[ \t]*'+re.escape(key)+r'[ \t]+[^\n]*',lambda _:key+' '+value,text)
    if n!=1:
        raise RuntimeError(key+' 应有一项，实际 '+str(n))
    return text

def lvs_correct(path):
    return path.exists() and re.search(r'#\s*CORRECT\s*#',path.read_text(errors='replace')) is not None

def drc(root):
    folder=root/'drc'; folder.mkdir()
    original=BASE/'drc_local_t1bnqyve/run.drc'
    text=original.read_text()
    text=directive(text,'LAYOUT PATH','"'+str(FIXED/'layout.gds')+'"')
    text=directive(text,'LAYOUT PRIMARY','"'+TOP+'"')
    text=directive(text,'DRC RESULTS DATABASE','"drc.results" ASCII')
    text=directive(text,'DRC SUMMARY REPORT','"drc.summary" REPLACE HIER')
    (folder/'run.drc').write_text(text)
    run([CALIBRE,'-drc','-hier',str(folder/'run.drc')],folder,'run')
    report=(folder/'drc.summary').read_text(errors='replace')
    m=re.search(r'TOTAL DRC Results Generated:\s*(\d+)\s*\((\d+)\)',report)
    if not m:
        raise RuntimeError('DRC缺少完成统计：'+str(folder))
    result={'result_count':int(m[1]),'flat_result_count':int(m[2]),'pass':int(m[1])==int(m[2])==0}
    dump(folder/'result.json',result)
    print('修复版 DRC：'+str(result),flush=True)
    return result

def pex(root):
    # Only reuse a complete extraction of exactly the same GDS and CDL.
    for candidate in sorted(BASE.glob('pex_inv_*'),reverse=True):
        try:
            receipt=json.loads((candidate/'result.json').read_text())
            if (receipt.get('top')==TOP and receipt.get('netlist_generated')
                and len(receipt.get('steps',[]))==3
                and all(s.get('returncode')==0 for s in receipt['steps'])
                and sha(candidate/'layout.gds')==sha(FIXED/'layout.gds')
                and sha(candidate/'source.cdl')==sha(FIXED/'source.cdl')
                and lvs_correct(candidate/'lvs.rep')
                and (candidate/'distributed.dist').is_file()):
                print('复用已完成 PEX：'+str(candidate),flush=True)
                return candidate
        except (OSError,ValueError,KeyError):
            pass
    folder=root/'pex'; folder.mkdir()
    for name in ['layout.gds','source.cdl']:
        shutil.copy2(str(FIXED/name),str(folder/name))
    text=(REF/'cmos_inv_xrc.svrf').read_text()
    text=re.sub('cmos_inv',TOP,text,flags=re.I)
    for key,value in {'LAYOUT PATH':str(folder/'layout.gds'),'SOURCE PATH':str(folder/'source.cdl'),
                      'LAYOUT PRIMARY':TOP,'SOURCE PRIMARY':TOP}.items():
        text,n=re.subn(r'(?im)^[ \t]*'+key+r'[ \t]+"[^"]*"',lambda _:key+' "'+value+'"',text)
        if n!=1:
            raise RuntimeError('PEX配置异常：'+key)
    text=re.sub(r'\bGROUND\s+VSS\b','GROUND gnd',text,flags=re.I)
    deck=folder/'run.svrf'; deck.write_text(text)
    commands=[
        ('01_lvs_database',[CALIBRE,'-lvs','-hier','-hcell',str(RULES/'hcell_list'),'-spice','./svdb/'+TOP+'.sp',str(deck)]),
        ('02_extract_rc',[CALIBRE,'-xrc','-pdb','-rcc','-xcell',str(RULES/'xcell_list'),str(deck)]),
        ('03_write_netlist',[CALIBRE,'-xrc','-fmt','-all',str(deck)]),
    ]
    receipt={'top':TOP,'steps':[],'netlist_generated':False}
    for name,command in commands:
        run(command,folder,name,180)
        receipt['steps'].append({'stage':name,'returncode':0,'command':command})
        dump(folder/'result.json',receipt)
        if name=='01_lvs_database' and not lvs_correct(folder/'lvs.rep'):
            raise RuntimeError('PEX规则下LVS未匹配，见 '+str(folder/'lvs.rep'))
    main=folder/'distributed.dist'
    if not main.is_file() or not main.stat().st_size:
        raise RuntimeError('未生成distributed.dist，见 '+str(folder))
    receipt['netlist_generated']=True
    dump(folder/'result.json',receipt)
    return folder

def subckt(text, top):
    lines=text.splitlines()
    for i,line in enumerate(lines):
        m=re.match(r'(?i)^\s*\.subckt\s+(\S+)\s*(.*)',line)
        if m and m[1].lower()==top.lower():
            rest=m[2]
            for following in lines[i+1:]:
                if following.lstrip().startswith('+'):
                    rest+=' '+following.lstrip()[1:]
                else:
                    break
            return m[1],rest.split('$')[0].split()
    raise RuntimeError('PEX主文件未找到顶层声明：'+top)

def prepare(root, extracted, vdd):
    source=BASE/'day2_slow_jwmgorxd/netlist'
    if not (source/'input.scs').is_file():
        raise RuntimeError('找不到已验证慢脉冲测试台：'+str(source))
    original=(source/'input.scs').read_text()
    block=re.search(r'(?ims)^[ \t]*subckt[ \t]+inv_yn_day2[ \t]+([^\n]+)\n.*?^[ \t]*ends\b[^\n]*',original)
    if not block:
        raise RuntimeError('未找到原始反相器subckt，停止自动替换')
    ports=block[1].split()
    if set(p.lower() for p in ports)!={'gnd','in','out','vdd'}:
        raise RuntimeError('原始测试台端口不是预期四端口：'+str(ports))
    inst=re.search(r'(?im)^[ \t]*(I0)[ \t]*\(([^)]*)\)[ \t]+inv_yn_day2\b[^\n]*',original)
    if not inst or len(inst[2].split())!=4:
        raise RuntimeError('无法唯一确定测试台I0实例')
    mapping=dict(zip([p.lower() for p in ports],inst[2].split()))
    pex_text=(extracted/'distributed.dist').read_text(errors='replace')
    extracted_top,extracted_ports=subckt(pex_text,TOP)
    normalized=[p.strip('"').lower() for p in extracted_ports]
    if set(normalized)!={'gnd','in','out','vdd'} or len(normalized)!=4:
        raise RuntimeError('PEX端口需人工核对：'+str(extracted_ports))
    # Validate the test supply rather than silently changing the experiment.
    supply=re.search(r'(?im)^\s*V0\s*\([^\n]*\)[^\n]*\bdc\s*=\s*([0-9.eE+-]+)',original)
    if not supply or abs(float(supply[1])-vdd)>1e-9:
        raise RuntimeError('测试台V0供电不符，未自动改动。预期 '+str(vdd))
    for mode in ['pre','post']:
        work=root/mode
        shutil.copytree(str(source),str(work))
        text=original
        if mode=='post':
            for file in extracted.glob('distributed.dist*'):
                if file.is_file():
                    shutil.copy2(str(file),str(work/file.name))
            text=text[:block.start()]+'\nsimulator lang=spice\n.include "distributed.dist"\nsimulator lang=spectre\n'+text[block.end():]
            new_instance='I0 ('+' '.join(mapping[p] for p in normalized)+') '+extracted_top
            text,n=re.subn(r'(?im)^[ \t]*I0[ \t]*\([^)]*\)[ \t]+inv_yn_day2\b[^\n]*',lambda _:new_instance,text)
            if n!=1:
                raise RuntimeError('后仿实例替换失败')
        text+='\nsave '+mapping['in']+' '+mapping['out']+'\n'
        (work/'input.scs').write_text(text)
    manifest={'testbench_source':str(source),'original_testbench_sha256':sha(source/'input.scs'),
              'layout_gds_sha256':sha(FIXED/'layout.gds'),'source_cdl_sha256':sha(FIXED/'source.cdl'),
              'pex_directory':str(extracted),'pex_ports':extracted_ports,'testbench_mapping':mapping,
              'pre_post_change':'Replace DUT with extracted subcircuit; retain original test conditions.',
              'vdd':vdd}
    dump(root/'inputs.json',manifest)
    return mapping

def simulate(root, mode):
    work=root/mode
    run(['srun','--immediate=30','--cpus-per-task=3','--mem=3GB','--time=00:05:00',
         '--chdir='+str(work),SPECTRE,'input.scs','-raw','./psf','+log','./spectre.out'],work,'simulation',360)
    log=(work/'spectre.out').read_text(errors='replace')
    if not re.search(r'spectre completes with\s+0 errors',log,re.I):
        raise RuntimeError('Spectre未确认0 errors：'+str(work/'spectre.out'))
    warnings=[]
    lines=log.splitlines()
    for i,line in enumerate(lines):
        if re.search(r'CMI-2441|SFE-1131',line):
            warnings.append('\n'.join(lines[i:i+4]))
    dump(work/'warnings.json',warnings)
    return warnings

def export_wave(root, mode, mapping):
    work=root/mode
    ocean=shutil.which('ocean')
    if not ocean:
        for name in ['/opt/cadence/IC231/tools/dfII/bin/ocean','/opt/cadence/IC231/tools/bin/ocean']:
            if Path(name).is_file():
                ocean=name; break
    if not ocean:
        raise RuntimeError('找不到ocean，仿真结果已保存：'+str(work/'psf'))
    script=work/'export.ocn'
    script.write_text('openResults("'+str(work/'psf')+'")\nselectResult(\'tran)\n'
        +'ocnPrint(?output "'+str(work/'waves.txt')+'" ?numberNotation \'scientific ?precision 12 ?width 24 '
        +'v("/'+mapping['in']+'") v("/'+mapping['out']+'"))\nexit()\n')
    run([ocean,'-nograph','-restore',str(script)],work,'wave_export',120)
    path=work/'waves.txt'
    if not path.exists():
        raise RuntimeError('OCEAN未生成波形文本：'+str(work/'wave_export.log'))
    rows=[]
    for line in path.read_text(errors='replace').splitlines():
        fields=line.split()
        if len(fields)!=3:
            continue
        try:
            row=tuple(float(x.replace('D','E').replace('d','e')) for x in fields)
        except ValueError:
            continue
        if all(math.isfinite(x) for x in row):
            rows.append(row)
    if len(rows)<20 or any(b[0]<=a[0] for a,b in zip(rows,rows[1:])):
        raise RuntimeError('波形文本格式不符合三列递增时间，保留文件供核对：'+str(path))
    with (work/'waves.csv').open('w',newline='') as f:
        w=csv.writer(f); w.writerow(['time_s','vin_V','vout_V']); w.writerows(rows)
    return rows

def crossings(rows,col,threshold,rising):
    values=[]
    for a,b in zip(rows,rows[1:]):
        va,vb=a[col],b[col]
        hit=(va<threshold<=vb) if rising else (va>threshold>=vb)
        if hit:
            values.append(a[0]+(threshold-va)*(b[0]-a[0])/(vb-va))
    return values

def metrics(rows,vdd):
    events=sorted([(t,True) for t in crossings(rows,1,.5*vdd,True)]
                  +[(t,False) for t in crossings(rows,1,.5*vdd,False)])
    samples={'tpHL_s':[],'tpLH_s':[],'rise_s':[],'fall_s':[],'VOH_V':[],'VOL_V':[]}
    details=[]
    # Exclude the initial high/low pair. Match output edges inside each input half-period.
    for index,(start,input_rises) in enumerate(events):
        if index<2:
            continue
        end=events[index+1][0] if index+1<len(events) else rows[-1][0]
        output_rises=not input_rises
        hit={}
        for fraction in [.1,.5,.9]:
            matches=[t for t in crossings(rows,2,vdd*fraction,output_rises) if start<=t<end]
            hit[fraction]=matches[0] if matches else None
        if hit[.5] is not None:
            samples['tpHL_s' if input_rises else 'tpLH_s'].append(hit[.5]-start)
        if hit[.1] is not None and hit[.9] is not None:
            delta=(hit[.9]-hit[.1]) if output_rises else (hit[.1]-hit[.9])
            if delta>=0:
                samples['rise_s' if output_rises else 'fall_s'].append(delta)
        plateau=[row[2] for row in rows if start+.8*(end-start)<=row[0]<end]
        if plateau:
            samples['VOL_V' if input_rises else 'VOH_V'].append(statistics.median(plateau))
        details.append({'input_50_s':start,'window_end_s':end,'input_rises':input_rises,'output_crossings':hit})
    result={key:statistics.median(values) if values else None for key,values in samples.items()}
    result['samples']=samples
    result['edge_windows']=details
    result['full_swing']=result['VOH_V'] is not None and result['VOL_V'] is not None and result['VOH_V']>=.9*vdd and result['VOL_V']<=.1*vdd
    return result

def finish(args):
    root=Path(tempfile.mkdtemp(prefix='finish_',dir=str(BASE)))
    print('全部结果保存到：'+str(root),flush=True)
    state={'root':str(root),'top':TOP,'started_at':datetime.now().astimezone().isoformat(),'completed':[]}
    dump(root/'status.json',state)
    try:
        lvs=FIXED/'checks/lvs_kfn38l8_/lvs.report'
        if not lvs_correct(lvs):
            raise RuntimeError('找不到已通过的本电路LVS报告：'+str(lvs))
        state['drc']=drc(root); state['completed'].append('drc_rechecked')
        extracted=pex(root); state['pex']=str(extracted); state['completed'].append('pex')
        mapping=prepare(root,extracted,args.vdd)
        warnings={}; results={}
        for mode in ['pre','post']:
            warnings[mode]=simulate(root,mode)
            state['completed'].append(mode+'_simulation')
            dump(root/'status.json',state)
            rows=export_wave(root,mode,mapping)
            results[mode]=metrics(rows,args.vdd)
            dump(root/mode/'metrics.json',results[mode])
            state['completed'].append(mode+'_metrics')
        comparison=[]
        for key in ['VOH_V','VOL_V','tpHL_s','tpLH_s','rise_s','fall_s']:
            a,b=results['pre'][key],results['post'][key]
            comparison.append({'metric':key,'pre':a,'post':b,'delta':None if a is None or b is None else b-a,
                               'change_percent':None if a in (None,0) or b is None else 100*(b-a)/a})
        with (root/'comparison.csv').open('w',newline='') as f:
            w=csv.DictWriter(f,fieldnames=list(comparison[0]));w.writeheader();w.writerows(comparison)
        dump(root/'comparison.json',{'rows':comparison,'warnings':warnings,'pre_post':results})
        complete=all(row['pre'] is not None and row['post'] is not None for row in comparison)
        state.update(finished=True,all_metrics_measured=complete,critical_model_warnings=any(warnings.values()),
                     pre_post_full_swing=all(r['full_swing'] for r in results.values()))
        report=['# 反相器前后仿比较','', '单元：'+TOP,'','LVS：CORRECT。',
                '本次DRC结果：'+str(state['drc']), '',
                '| 指标 | 前仿 | 后仿 | 变化量 | 变化百分比 |','|---|---:|---:|---:|---:|']
        for row in comparison:
            report.append('| '+' | '.join(str(row[k]) for k in ['metric','pre','post','delta','change_percent'])+' |')
        report+=['','时间单位为秒；电压单位为伏。延迟按对应输入输出50%VDD边沿测量；上升/下降时间按10%/90%VDD；排除最初一对输入边沿，保存各测量窗口并取中位数。',
                 '','完整摆幅检查：'+str(state['pre_post_full_swing']),
                 '模型尺寸/scale关键警告：'+str(state['critical_model_warnings']),
                 '','未测得的指标以空值保存，不填估计数。DRC未通过或模型范围未核准时，这些结果用于流程验证，不作工艺签核结论。',
                 '','LLM闭环和真实算法A/B对照尚未由本脚本执行。']
        (root/'report.md').write_text('\n'.join(report))
        print('\n比较结果：\n'+json.dumps(comparison,ensure_ascii=False,indent=2))
        print('汇总：'+str(root/'report.md'))
    except Exception as exc:
        state['finished']=False;state['error']=str(exc)
        print('\n停止位置：'+str(exc),flush=True)
    state['finished_at']=datetime.now().astimezone().isoformat()
    dump(root/'status.json',state)
    print('\n状态：\n'+json.dumps(state,ensure_ascii=False,indent=2))
    return 0 if state.get('finished') else 1

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--vdd',type=float,default=1.2)
    sys.exit(finish(parser.parse_args()))
