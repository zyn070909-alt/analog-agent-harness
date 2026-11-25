# Cc 单位错误真实诊断与恢复演示记录

- 日期：2026-11-25
- 任务目录：`/home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/v02-cc-error-real1`
- 案例：`tools/paper_repro/examples/cases/tc2_stage/case_cc_error.vm.example.json`
- 状态：`completed`
- 工作模式：`regression`
- 提取 LLM：真实 openai-compatible API
- 诊断 LLM：真实 openai-compatible API
- 构建器：`tools/paper_repro/build_tc2_template.py`
- 仿真：真实 Spectre
- 对比：五项全部 PASS

## 启动命令

```bash
TASK=/home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/v02-cc-error-real1

python3 tools/paper_repro/paper_repro.py start   --case-config tools/paper_repro/examples/cases/tc2_stage/case_cc_error.vm.example.json   --runs-dir /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs   --task-dir "$TASK"   --llm-provider openai   --llm-config /home/DataTransfer/RFRL39_AgentHarness/restricted/llm_config.json
```

13 个候选字段均为 `accept` 后生成人工确认文件。继续命令：

```bash
python3 tools/paper_repro/paper_repro.py continue   --task-dir "$TASK"   --confirmation "$TASK/review/confirmation.json"   --run-timeout-s 3600
```

## 注入与修复

- 注入位置：`parameters.json.Cc`
- 注入值：`1.2`
- 冻结规格：`bias.Cc = 1.2 pF`
- 诊断动作：`restore_confirmed_field`
- 恢复后的 SI 值：`1.2e-12 F`
- 执行器只允许修改 `bias.Cc`
- 修复前保存 checkpoint

checkpoint 路径：

```text
diagnosis/checkpoints/20261125T040635Z/circuit-interface
```

checkpoint 参数：

```json
{
  "Ib": "1e-06",
  "Cc": "1.2",
  "Rz": "650"
}
```

修复后最终网表：

```spectre
parameters ... Cc=1.2e-12 Ib=1e-06 ...
C1 (Vout 0) capacitor c=4e-12
```

## 预算与结果

```text
diagnosis_rounds: 1
repair_attempts: 1
simulations: 1
status: completed
comparison: PASS
```

指标与正常任务一致：

| 指标 | 结果 |
|---|---:|
| Gain | 111.586469981 dB |
| BW | 43.427437437 Hz |
| UGF | 13666578.533 Hz |
| PM | 44.745805117 deg |
| Noise | 1.78929e-6 V/sqrt(Hz) |

VM-only evidence:

```text
diagnosis/error.json
diagnosis/action.json
diagnosis/checkpoints/20261125T040635Z/
run/run_result.json
output/comparison.json
task_record.json
report/final_report.md
```

整目录不提交 Git；本记录仅保留允许共享的摘要和命令。
