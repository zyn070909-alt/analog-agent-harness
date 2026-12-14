# 演示兜底说明（现场备用卡）

> 用途：答辩/演示现场，主流程卡住或服务异常时的快速恢复。整卡约半页 A4。

## ① 标准 Prompt（现场照念，每次用「全新会话」）

**SMIC110 反相器（Spectre 前后仿）**
> Run exactly one fresh live run_spectre_compare tool call, with post_netlist ic_agent_runs/calibre_inv_cand_size_opt_1796779644504618885_464929_0/pex/distributed.dist and pre_netlist ic_agent_runs/inv_cand_size_opt_source.cdl. Report the measured VOH, VOL, tpHL, tpLH, rise, fall, and Spectre error/warning counts for each run, with evidence paths. Do not modify any design cell or retry the run.

**SMIC55 运放（自主优化闭环）**
> 请完成 SMIC55 基础运放（basic_opamp）的自主分析与尺寸优化闭环：1) 先调用 gnn_analyze_netlist 分析 basic-opamp.g13c8nt4/input.scs 提取对称器件对与敏感网络；2) 调用 size_opamp（native_oa=false, max_trials=12）目标约束 min_gain_db=38.0、min_ugf_hz=50000000、max_idd_a=0.00012、min_vout_v=0.50、max_vout_v=0.85，迭代寻找满足全部指标的尺寸；3) 输出基准（trial 1）与最优候选实测对比表（低频增益 dB、UGB MHz、相位裕度 °、电源电流 µA、输出直流 V、Spectre 错误数）及运行目录路径。

**Virtuoso OA 版图（只读展示）**
> Open the saved inverter candidate read-only and raise the Virtuoso layout window.

## ② 备份会话 ID（现场直接回放，不必重跑）

| 用途 | 会话 ID | 观察点 |
| --- | --- | --- |
| SMIC110 Spectre 对比 | `1796904655139390187-616428-0` | obs. 1 |
| SMIC110 完整调尺寸历史 | `1796779503491547486-464929-0` | obs. 9 / 12 / 16 / 19 |
| SMIC55 运放优化 | `1796963051627380612-710007-0` | obs. 5–6 |
| Virtuoso OA 只读展示 | `1796963247524954968-712882-0` | obs. 1 |

## ③ 一键重启（五项服务异常时）

```bash
# 1) 开隧道（Mac 上执行，保持窗口不关）
ssh -N -o ExitOnForwardFailure=yes -L 8765:127.0.0.1:8765 -L 6080:127.0.0.1:6080 RFRL39@10.161.120.118

# 2) 一键重启五项服务（远端执行）
ssh RFRL39@10.161.120.118 'bash ~/restart_services.sh'
```

重启脚本全文见 `scripts/restart_services.sh`（按当前运行进程的实测命令还原；正式演示前建议在低峰期实测一次）。