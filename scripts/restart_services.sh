#!/usr/bin/env bash
# analog-agent-harness 五项服务一键重启（在 RFRL39@10.161.120.118 上执行）
# 用法：ssh RFRL39@10.161.120.118 'bash ~/restart_services.sh'
set -u
export DISPLAY=:55

CIW_DIR=/home/RFRL39/.virtuoso-bridge/analog-harness/ciw-72f2zVWy
PROJ_CDSLIB=/home/project/SMIC110MMRF/ZYN/cds.lib

echo '[1/5] 停止旧进程'
pkill -f 'Xvnc :55'                                2>/dev/null
pkill -f 'dfII/bin/64bit/virtuoso'                 2>/dev/null
pkill -f 'ramic_bridge_daemon_3.py'                2>/dev/null
pkill -f 'websockify.*6080'                        2>/dev/null
pkill -f 'ic-agent web --bind 127.0.0.1:8765'      2>/dev/null
sleep 6

echo '[2/5] Xvnc :55'
nohup Xvnc :55 -localhost -SecurityTypes None -geometry 1280x800 -depth 24 -nolisten tcp \
  >/tmp/xvnc55.log 2>&1 &
sleep 3

echo '[3/5] Virtuoso CIW + Bridge 守护进程'
# 若重启报 lock 冲突：先确保旧进程已停干净，再手动清理 $CIW_DIR 下 .cdslck / .nfs* 后重试
nohup /opt/cadence/IC231/tools/dfII/bin/64bit/virtuoso \
  -cdslib "$PROJ_CDSLIB" \
  -log "$CIW_DIR/CIW.log" \
  -restore "$CIW_DIR/virtuoso_setup.il" \
  >/tmp/virtuoso_ciw.log 2>&1 &
sleep 25

echo '[4/5] noVNC (websockify 6080 -> 5955)'
nohup /bin/python3 -m websockify --web /opt/ocad/tools/novnc/web \
  127.0.0.1:6080 127.0.0.1:5955 >/tmp/novnc.log 2>&1 &
sleep 3

echo '[5/5] ic-agent web'
cd /home/RFRL39/ic-agent-audit || exit 1
export IC_AGENT_BASE_URL=http://10.161.120.48:3458/v1
export IC_AGENT_MODEL=deepseek-v4.1-flash-1017
export IC_AGENT_API_KEY="$(cat ~/.config/ic-agent.key)"
export IC_AGENT_VNC_URL='http://127.0.0.1:6080/vnc.html?autoconnect=true&resize=scale'
export IC_AGENT_VNC_PROJECT=/home/project/SMIC110MMRF/ZYN
nohup ./target/debug/ic-agent web --bind 127.0.0.1:8765 >/tmp/ic-agent-web.log 2>&1 &
sleep 3

echo 'restart done. 建议随后运行五项服务健康检查。'