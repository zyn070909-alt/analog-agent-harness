#!/bin/bash
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
REMOTE="RFRL39@10.161.120.118"
DEST="/home/project/SMIC110MMRF/ZYN/deepseek_eda_agent"
ssh "$REMOTE" "mkdir -p '$DEST'"
scp "$HERE/agent.py" "$HERE/README.md" "$HERE/REPORT_BRIEF.md" "$REMOTE:$DEST/"
echo '安装完成。接下来在隐藏输入提示里输入中转API Key；无需鉴权则直接回车。'
ssh -t "$REMOTE" 'cd /home/project/SMIC110MMRF/ZYN && /home/RFRL39/.venvs/oa-git/bin/python deepseek_eda_agent/agent.py --steps 30 --minutes 25 --task "基于现有LVS CORRECT的inv_fix_KMHIBp反相器，完成一次真实自主设计迭代。先核验已有证据和build.il，只修改本会话脚本和新建唯一命名OA单元；不得覆盖原单元或PDK。读取DRC具体违规，提出并实施一轮可验证的几何改进，导出GDS并运行真实DRC/LVS，对照原始52条DRC和LVS CORRECT记录变化。最多3次修复，保留LVS通过且DRC更少的候选；预算不足则保留所有结果并如实说明。若尚无更好候选，必须报告失败原因，不能声明设计完成。输出本轮REPORT.md，包含输入来源、实际操作、报告路径、最优候选、剩余问题。"'
