# Harness v0.2 统一入口与案例接口

- 日期：2026-11-25
- 目标基线：最新 `codex/harness-v01`，必须包含 `a5d7731`
- 状态：本地实现中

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
python tools/paper_repro/paper_repro.py start \
  --case-config tools/paper_repro/examples/cases/tc2_stage/case.vm.example.json \
  --runs-dir /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs \
  --llm-provider openai \
  --llm-config /home/DataTransfer/RFRL39_AgentHarness/restricted/llm_config.json
```

没有确认文件时，任务停在 `needs_review`。

### 人工确认后继续

```bash
python tools/paper_repro/paper_repro.py continue \
  --task-dir /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/<task-id> \
  --confirmation /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/<task-id>/review/confirmation.json
```

### 查看状态

```bash
python tools/paper_repro/paper_repro.py status \
  --task-dir /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/<task-id>
```

## 三、案例接口

核心输入字段：

```text
case_id
evidence_package
base_spec
measurement_definition
lab_config
baseline
template_builder
budgets
diagnosis
```

示例：

- `tools/paper_repro/examples/cases/tc2_stage/case.json`
- `tools/paper_repro/examples/cases/tc2_stage/case.vm.example.json`
- `tools/paper_repro/examples/cases/tc2_stage/case_cc_error.vm.example.json`

核心流程根据案例配置加载构建器、基准和测量定义，不判断具体是否是 TC2_stage。

## 四、任务记录

每个任务生成：

```text
input/case_config.json
state.json
task_record.json
```

`task_record.json` 是 v0.2 的正式任务记录，包含：

- case_id
- spec_version
- model
- builder
- baseline
- budgets
- budget_usage
- checkpoints
- diagnosis
- stages
- stop_reason

## 五、Cc 单位错误恢复

错误案例配置：

```text
tools/paper_repro/examples/cases/tc2_stage/case_cc_error.json
```

本地测试使用 fixture 诊断响应：

```text
tools/paper_repro/examples/cases/tc2_stage/response_cc_restore.json
```

真实 VM 案例：

```text
tools/paper_repro/examples/cases/tc2_stage/case_cc_error.vm.example.json
```

允许的动作：

```text
restore_confirmed_field
request_human
stop
```

执行规则：

- 只允许恢复案例配置指定的字段。
- 恢复值必须与冻结确认规格完全一致。
- 不接受未授权字段。
- 不接受没有证据编号的修复建议。
- 修复前保存 checkpoint。
- 失败不覆盖上一次有效结果。
- 诊断、修复和总仿真次数受 `budgets` 限制。

## 六、当前本地验证

```text
paper_repro tests: 21/21 PASS
repro tests:       17/17 PASS
harness tests:      9/9 PASS
```

## 七、仍需完成

- 在包含 `a5d7731` 的最新基线上重新应用并验证。
- 接入真实 LLM 诊断配置并完成 Cc 错误恢复演示。
- 叶柳正式 TC2 构建器已在 `a5d7731` 中提供；Miller 4.3.2 第二案例仍待补充。
- 完成真实正常任务演示、真实错误任务演示和跨案例检查。
- 将受限文件和运行目录排除在 Git 之外。