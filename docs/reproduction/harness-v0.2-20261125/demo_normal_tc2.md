# 正常 TC2_stage 真实任务演示记录

- 日期：2026-11-25
- 任务目录：`/home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/v02-normal-real11`
- 案例：`tools/paper_repro/examples/cases/tc2_stage/case.vm.example.json`
- 状态：`completed`
- 停止原因：`completed`
- 工作模式：`regression`
- LLM：真实 openai-compatible API，非 fixture
- 构建器：`tools/paper_repro/build_tc2_template.py`
- 仿真：真实 Spectre
- 对比：五项全部 PASS

## 启动命令

```bash
TASK=/home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/v02-normal-real11

python3 tools/paper_repro/paper_repro.py start   --case-config tools/paper_repro/examples/cases/tc2_stage/case.vm.example.json   --runs-dir /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs   --task-dir "$TASK"   --llm-provider openai   --llm-config /home/DataTransfer/RFRL39_AgentHarness/restricted/llm_config.json
```

启动后停在 `needs_review` / `human_confirmation_required`。确认模板 13 个字段均为 `accept`，确认文件哈希与候选规格一致。

## 继续命令

```bash
python3 tools/paper_repro/paper_repro.py continue   --task-dir "$TASK"   --confirmation "$TASK/review/confirmation.json"   --run-timeout-s 3600
```

## 结果

```text
status: completed
current_stage: report
stop_reason: completed
stages.evidence_validation: success
stages.llm_extraction: success
stages.confirmation: success
stages.template_build: success
stages.simulation: success
stages.measurement: success
stages.comparison: success
budget_usage.simulations: 1
```

指标：

| 指标 | 结果 |
|---|---:|
| Gain | 111.586469981 dB |
| BW | 43.427437437 Hz |
| UGF | 13666578.533 Hz |
| PM | 44.745805117 deg |
| Noise | 1.78929e-6 V/sqrt(Hz) |

对比：

```text
comparison.status: PASS
comparison.overall_pass: true
```

VM-only evidence:

```text
run/run_result.json
output/comparison.json
build/build_manifest.json
task_record.json
report/final_report.md
```

整目录不提交 Git；本记录仅保留允许共享的摘要和命令。
