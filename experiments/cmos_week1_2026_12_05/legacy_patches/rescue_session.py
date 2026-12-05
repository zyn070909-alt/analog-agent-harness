#!/usr/bin/env python3
"""Repair this paused session without touching OA databases or their locks."""
import fcntl
import json
from pathlib import Path
import sys
import time

ROOT = Path('/home/project/SMIC110MMRF/ZYN')

HELPER = r'''#!/usr/bin/env python3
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
'''


def repair_agent(path):
    original = path.read_text()
    updated = original.replace('env=env, stdout=stream, stderr=subprocess.STDOUT,',
                               'env=env, stdin=subprocess.DEVNULL, stdout=stream, stderr=subprocess.STDOUT,')
    if 'stdin=subprocess.DEVNULL' not in updated:
        raise RuntimeError('Agent版本不匹配，未修改')
    compile(updated, str(path), 'exec')
    if original != updated:
        path.with_name('agent.py.before_batch_fix_' + str(time.time_ns())).write_text(original)
        temp = path.with_suffix('.tmp')
        temp.write_text(updated)
        temp.replace(path)


def compact(session):
    path = session / 'state.json'
    state = json.loads(path.read_text())
    if state.get('pending'):
        raise RuntimeError('存在未确认的pending操作，保留原状态，不自动压缩')
    stamp = str(time.time_ns())
    backup = session / ('state.before_rescue_' + stamp + '.json')
    backup.write_bytes(path.read_bytes())
    helper = session / 'run_skill.py'
    compile(HELPER, str(helper), 'exec')
    helper.write_text(HELPER)
    handoff = '''本轮压缩交接，保留原目标和已有文件。当前已真实执行30步，但没有验证成功候选。
已查明：cand1_build.il在第11行dbCopyCellView参数不足（给2个，至少需要4个），
load报错后进入交互提示符，导致长时间等待。随后cand1_a.il重用
ZYN_BRIDGE_DAY1/inv_iter_ktumwy70a/layout，在第43行因数据库锁失败。
旧进程曾产生panic文件。不需要恢复这个失败候选，不删除锁，不终止GUI或其他进程。
下一轮必须用新唯一命名单元：inv_auto_''' + stamp + '''。
此前读取的大量规则有日志tool_004..025，解析脚本也在会话目录，勿重读完整PDK。
立刻推进候选实现：一次读取cand1_a.il和本会话脚本清单，复用现有基础几何，
用新单元名生成脚本；不要再使用错误的dbCopyCellView调用。
从已有充分依据的修改开始，不要求一次解决所有密度问题。最多3轮候选。
SKILL脚本必须保存关闭数据库，失败必须error()，不要在脚本内写exit()。
调用已提供的run_skill.py运行脚本；它以errset捕获load错误并退出，不会停在提示符。
示例：/home/RFRL39/.venvs/oa-git/bin/python "''' + str(helper) + '''" "新脚本绝对路径"
该命令工具timeout设120；若helper加--timeout240，则工具timeout设300。
guard_load_ok只表示脚本加载，不表示候选成功；还要确认dbSave、GDS存在及真实DRC/LVS。
每次输出一个短JSON动作，写脚本每段不超过2500字符；不要输出长篇分析。
先完成一个候选的GDS+DRC+LVS，然后写对照报告。预算不足保留真实失败结果。
原合格LVS单元inv_fix_KMHIBp和PDK、历史结果只读。不能通过改规则获得通过。
'''
    # Preserve original system policy and user task, discard bulky tool transcripts.
    state['messages'] = state['messages'][:2] + [{'role': 'user', 'content': handoff}]
    state['status'] = 'ready_after_context_compaction'
    state['truncation_retries'] = 0
    state['compaction_backup'] = str(backup)
    state.pop('final', None)
    temp = path.with_suffix('.tmp')
    temp.write_text(json.dumps(state, ensure_ascii=False, indent=2))
    temp.replace(path)
    print('已保留原目标、压缩上下文；历史备份：', backup)
    print('已提供报错自动退出的SKILL运行器：', helper)


def main():
    session = ROOT / 'autonomous_runs/deepseek_ktumwy70'
    lock = (session / 'session.lock').open('a')
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        sys.exit('会话仍在运行，未修改。')
    repair_agent(ROOT / 'deepseek_eda_agent/agent.py')
    compact(session)
    print('修复完成，可以恢复同一会话。原版图和锁文件均未修改。')


if __name__ == '__main__':
    main()
