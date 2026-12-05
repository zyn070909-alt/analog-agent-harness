#!/bin/bash
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
REMOTE="RFRL39@10.161.120.118"
DEST="/home/project/SMIC110MMRF/ZYN/deepseek_eda_agent"
ssh "$REMOTE" 'set -e; d=/home/project/SMIC110MMRF/ZYN/deepseek_eda_agent; mkdir -p "$d"; if [ -f "$d/agent.py" ]; then cp -p "$d/agent.py" "$d/agent.py.before_step2_$(date +%s)"; fi'
scp "$HERE/agent.py" "$HERE/eda_runner.py" "$HERE/GOAL.txt" "$REMOTE:$DEST/"
echo '框架已更新。输入实验室SSH密码和隐藏的中转API Key后，开始新的自主改图验收会话。'
ssh -t "$REMOTE" 'cd /home/project/SMIC110MMRF/ZYN && /home/RFRL39/.venvs/oa-git/bin/python deepseek_eda_agent/agent.py --require-verification --steps 30 --minutes 25 --task "$(cat deepseek_eda_agent/GOAL.txt)"'
