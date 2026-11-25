# Harness v0.2 统一入口与案例接口

- 日期：2026-11-25
- 目标基线：`codex/harness-v01`，必须包含 `a5d7731`
- 交付分支：`feat/harness-v0.2-20261125`
- 状态：PR #6 已合并；返工修复待提交独立 PR；叶柳审核为 `accept_with_conditions`
- 测试目标：`paper_repro 33/33`、`repro 18/18`、`harness 9/9`

## 一、固定阶段

```text
evidence_input
llm_extraction
spec_validation
needs_review_or_confirmation
template_build
simulation
comparison
diagnosis_or_finish
report
```

## 二、统一命令

### 启动

```bash
python3 tools/paper_repro/paper_repro.py start \
  --case-config <case-config.json> \
  --runs-dir /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs \
  --task-dir /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/<task-id> \
  --llm-provider openai \
  --llm-config /home/DataTransfer/RFRL39_AgentHarness/restricted/llm_config.json
```

### 人工确认后继续

```bash
python3 tools/paper_repro/paper_repro.py continue \
  --task-dir <task-dir> \
  --confirmation <task-dir>/review/confirmation.json \
  --run-timeout-s 3600
```

### 查看状态

```bash
python3 tools/paper_repro/paper_repro.py status --task-dir <task-dir>
```

## 三、案例接口

```text
case_id
evidence_package
base_spec
measurement_definition
lab_config
baseline
template_builder.path
template_builder.template_root
budgets
diagnosis（可选）
```

核心流程不再按 `TC2_stage` 写死；builder、baseline 和 measurement 都来自案例配置。案例配置中的路径必须存在，否则在 LLM 调用和仿真之前停止。

## 四、任务目录

```text
input/case_config.json
state.json
task_record.json
review/candidate_spec.json
review/confirmation.template.json
review/confirmation.json
review/confirmed_spec.json
build/build_manifest.json
build/build_check.json
run/run_result.json
output/comparison.json
diagnosis/error.json
diagnosis/action.json
diagnosis/checkpoints/<checkpoint>/circuit-interface/
report/final_report.md
```

## 五、真实演示

- [正常 TC2 real LLM + 真实 Spectre](demo_normal_tc2.md)
- [Cc 单位错误恢复](demo_cc_error.md)
- [Miller 4.3.2 真实 STB 回归](demo_miller.md)
- [跨案例检查](cross_case_check.md)
- [案例接口清单](case_interfaces.md)
- [模板与来源表](template_sources.md)
- [演示证据摘要 JSON](demo_evidence_summary.json)
- [未完成项](unfinished_items.md)
- [PR 描述草稿](pr_description.md)

## 六、测试

```bash
export PYTHONUTF8=1
export PYTHONIOENCODING=utf-8

python3 -m unittest discover -s tools/paper_repro/tests -q
python3 -m unittest discover -s tools/repro/tests -q
python3 -m unittest discover -s harness/tests -q
```

目标结果：

```text
paper_repro: 33/33 PASS
repro:       18/18 PASS
harness:      9/9 PASS
```

## 七、脱敏证据导出

真实任务完成后，使用以下命令导出可共享的脱敏证据：

```bash
python3 tools/paper_repro/export_sanitized_evidence.py \
  --normal-task /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/v02-normal-real11 \
  --cc-task /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/v02-cc-error-real1 \
  --miller-task /home/DataTransfer/RFRL39_YeLiu/miller-harness-runs/miller-20261125-134104 \
  --output /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/sanitized-evidence-20261125
```

导出内容包括：

- `task_record.json` 的脱敏副本；
- LLM provider、调用返回码、runner 命令和返回码；
- `run_result.json` 和比较结果；
- Cc 错误任务的诊断输入、动作、差异和 checkpoint 文件清单；
- SHA-256 清单。

不导出网表、PSF、工艺文件、密钥或完整 Spectre 日志。绝对私有路径会替换为 `<REDACTED_PATH>/<basename>`。

## 八、已知限制

- TC2 任务继续采用回归模式，保留 M8、M10、scale=0.9 等已知限制。
- Miller 4.3.2 使用导出网表和 STB loop-gain 回归；baseline 标记为 `provisional`，论文图 4-15 的对应关系仍待确认。
- Miller 运行使用叶柳分支 `29cbb88` 的专用 builder 和 baseline；不得串用 TC2 的 4 pF 负载、拓扑或 baseline。
- 真实运行目录、受限网表、PSF、密钥和实验室配置不得提交 Git。
- PR #6 已合并，目标分支 `codex/harness-v01` 已包含本次交付。
