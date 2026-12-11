# Live demo runbook

From the Mac, open the tunnel and keep it running. Open `http://127.0.0.1:8765/` and select the project `/home/project/SMIC110MMRF/ZYN`.

```sh
ssh -N -o ExitOnForwardFailure=yes -L 8765:127.0.0.1:8765 -L 6080:127.0.0.1:6080 RFRL39@10.161.120.118
```

Use each tested prompt in a fresh session. For immediate playback, select the corresponding saved session in the left pane.

1. **SMIC110 Spectre** — `1796904655139390187-616428-0`, obs. 1. Full sizing history `1796779503491547486-464929-0`, obs. 9, 12, 16, 19.
   > Run exactly one fresh live run_spectre_compare tool call, with post_netlist ic_agent_runs/calibre_inv_cand_size_opt_1796779644504618885_464929_0/pex/distributed.dist and pre_netlist ic_agent_runs/inv_cand_size_opt_source.cdl. Report the measured VOH, VOL, tpHL, tpLH, rise, fall, and Spectre error/warning counts for each run, with evidence paths. Do not modify any design cell or retry the run.
2. **SMIC55 sizing** — `1796963051627380612-710007-0`, obs. 5–6.
   > 请完成 SMIC55 基础运放（basic_opamp）的自主分析与尺寸优化闭环：1) 先调用 gnn_analyze_netlist 分析 basic-opamp.g13c8nt4/input.scs 提取对称器件对与敏感网络；2) 调用 size_opamp（native_oa=false, max_trials=12）设定目标约束：min_gain_db=38.0、min_ugf_hz=50000000、max_idd_a=0.00012、min_vout_v=0.50、max_vout_v=0.85，迭代寻找满足全部指标的尺寸；3) 输出基准（trial 1）与最优候选的实测对比表（低频增益 dB、UGB MHz、相位裕度 °、电源电流 µA、输出直流电压 V、Spectre 错误数）以及运行目录路径。
3. **Virtuoso OA read-only display** — `1796963247524954968-712882-0`, obs. 1. Writeback history `1796963214623709213-712389-0`, obs. 1–2.
   > Open the saved inverter candidate read-only and raise the Virtuoso layout window.

Run the five-service health check from the Mac. Expect five `OK` lines.

```sh
ssh -o BatchMode=yes -o ConnectTimeout=8 RFRL39@10.161.120.118 'bash -s' <<'LAB_HEALTH'
set -eu
uid=$(id -u)
pgrep -u "$uid" -f '[X]vnc :55([[:space:]]|$)' >/dev/null
DISPLAY=:55 xwininfo -root >/dev/null
echo 'OK Xvnc :55'
DISPLAY=:55 xwininfo -root -children | awk '/Virtuoso.*Command Interpreter|Virtuoso.*CIW|Virtuoso.*Log:/{found=1} END{exit !found}'
echo 'OK Virtuoso CIW'
listeners=$(ss -H -lntp)
bridge_up=0
for pid in $(pgrep -u "$uid" -f '[/]ramic_bridge_daemon_3[.]py'); do
  if printf '%s\n' "$listeners" | grep -F "pid=$pid," >/dev/null; then bridge_up=1; fi
done
test "$bridge_up" = 1
echo 'OK Virtuoso Bridge listener'
test "$(curl --noproxy '*' -fsS -m 5 -o /dev/null -w '%{http_code}' http://127.0.0.1:6080/vnc.html)" = 200
echo 'OK noVNC HTTP 200'
test "$(curl --noproxy '*' -fsS -m 5 -o /dev/null -w '%{http_code}' http://127.0.0.1:8765/)" = 200
echo 'OK Rust Web HTTP 200'
LAB_HEALTH
```
