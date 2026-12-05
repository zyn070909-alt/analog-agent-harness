#!/usr/bin/env python3
"""Idempotent patch for the deployed version; preserves a backup before writing."""
from pathlib import Path
import sys

OLD = "        raw = ask(state['messages'])\n"
NEW = '''        try:
            raw = ask(state['messages'])
        except RuntimeError as exc:
            if str(exc) != '模型输出被截断；本次未执行工具':
                raise
            retries = state.get('truncation_retries', 0) + 1
            state['truncation_retries'] = retries
            state['messages'].append({'role': 'user', 'content':
                '上一条回答超过接口输出限制，被丢弃且未执行。不要重写整套方案。'
                '请立即将候选实现拆成小步骤：每条回答只含一个动作，'
                '每次写文件内容不超过2500字符，分成多个模块；'
                '使用shell追加时也必须限制长度。不要输出长篇分析或规则复述。'
                '先给最小可执行候选脚本，复用已核验的现有脚本，随后实际运行DRC/LVS。'})
            atomic(state_path, state)
            if retries >= 3:
                raise RuntimeError('连续3次输出截断，已保存状态；需检查中转token配置')
            print('输出截断，自动要求模型拆分为短动作重试。', flush=True)
            continue
        state['truncation_retries'] = 0
'''


def patch(path):
    text = path.read_text()
    if '输出截断，自动要求模型拆分为短动作重试。' in text:
        return False
    if text.count(OLD) != 1:
        raise RuntimeError('源文件版本不匹配，未修改')
    updated = text.replace(OLD, NEW)
    compile(updated, str(path), 'exec')
    backup = path.with_suffix('.py.before_truncation_fix')
    if not backup.exists():
        backup.write_text(text)
    temp = path.with_suffix('.py.tmp')
    temp.write_text(updated)
    temp.replace(path)
    return True


if __name__ == '__main__':
    p = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).with_name('agent.py')
    print('已修复输出截断自动重试。' if patch(p) else '已安装此修复。')
