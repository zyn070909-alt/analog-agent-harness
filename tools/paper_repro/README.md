# Paper-to-Reproduction Pipeline

把论文证据包转换为候选规格，经规则校验和人工确认后，调用受控模板构建器，再复用 `tools/repro` 完成运行、测量和基准比较。

## 流程

```text
论文证据包
→ 真实 LLM 提取候选规格
→ 规则校验（完整性、单位、来源、冲突）
→ 人工确认
→ 模板构建（独立任务目录）
→ 现有 runner
→ 指标提取与基准比较
→ 最终报告
```

## 一条启动命令

在仓库根目录执行：

```bash
python tools/paper_repro/paper_repro.py extract \
  --evidence tools/paper_repro/examples/tc2_stage.evidence.json \
  --spec-template tools/paper_repro/examples/tc2_stage.base_spec.json \
  --runs-dir tools/paper_repro/runs \
  --llm-provider codex
```

初始状态预期返回码为 `2`，停止原因是 `human_confirmation_required`。命令会输出任务目录、候选规格和确认文件模板。

## 人工确认

打开任务目录中的：

```text
review/confirmation.template.json
```

填写：

- `confirmer`
- `confirmed_at`
- `source`
- 每个字段的 `source`
- 缺失字段的 `value` 和 `unit`

默认 `baseline_suitability.decision=regression_mode`，表示当前 TC2 案例只用于流程回归：

- 不把 `baseline_suitability_confirmed` 改为 `true`
- 不宣称设计适用性通过
- 报告中固定记录 `design_suitability_status=needs_review`

若未来人工确认该基准可用于正式设计验收，才可改为 `accept`。

候选规格生成后若被修改，确认文件中的 `candidate_spec_sha256` 会失效，流程会拒绝继续。

## 人工确认后的继续运行命令

```bash
python tools/paper_repro/paper_repro.py continue \
  --task-dir tools/paper_repro/runs/<task-id> \
  --confirmation tools/paper_repro/runs/<task-id>/review/confirmation.json \
  --builder tools/paper_repro/examples/mock_template_builder.py \
  --lab-config tools/paper_repro/examples/lab_config.example.json \
  --baseline tools/repro/examples/metrics_baseline.json
```

`mock_template_builder.py` 和 `mock_run_once.py` 只用于脱敏集成测试，不代表真实 Spectre。

VM 中已有可运行模板时，可使用 `fallback_template_builder.py`：它从 lab config 的 `template_root` 复制现有 `dense_integration_1123`，清除旧结果，写入确认规格并生成 `build_manifest.json`。

所有确认尺寸在写入网表前都会通过 `repro_cli.normalize_quantity` 统一转换为 SI 值。例如 `24.8 um`、`24.8u + m` 和 `2.48e-5 m` 都会写为 `2.48e-05`。

正式联调时把 `--builder` 替换为叶柳交付的 TC2_stage 模板构建器，`--lab-config` 指向实验室本地模型配置。

## 模板构建器接口

```bash
python build_tc2_template.py \
  --spec /absolute/path/confirmed_spec.json \
  --task-dir /absolute/path/new_task_dir \
  --lab-config /absolute/path/local_lab_config.json
```

要求：

- `task-dir` 必须为新目录或空目录。
- 只允许写入 `task-dir`。
- 不支持的字段必须明确拒绝。
- 模型路径只能来自 `lab-config`。
- 必须生成 `build_manifest.json`。
- 成功返回 `0`；规格无效返回 `2`；构建失败返回 `3`。

最小输出：

```text
task-dir/
├── circuit-interface/
│   ├── parameters.json
│   ├── netlist/input.scs
│   └── run_once.py
└── build_manifest.json
```

`build_manifest.json` 必须包含：

- `status=success`
- `spec_sha256`
- `generated_files`，每项包含相对路径和 SHA256
- `run.workdir`
- `run.runner`
- `applied_fields`
- `fixed_connections`
- `checks`
- `warnings`

## 证据包

证据包是 JSON，至少包含：

```json
{
  "schema_version": "1.0",
  "package_id": "case-id",
  "evidence": [
    {
      "evidence_id": "E001",
      "locator": "论文表 4-22",
      "kind": "paper_direct",
      "text": "论文原文摘录"
    }
  ],
  "manual_additions": [
    {
      "evidence_id": "M001",
      "locator": "人工确认记录",
      "kind": "manual",
      "text": "人工补充内容"
    }
  ]
}
```

`evidence` 和 `manual_additions` 中使用同一编号空间，编号不得重复。

当前工具抽取以下 13 个关键字段：

```text
model.name
model.corner
dimensions.W1 / W2 / L1 / L2
bias.Ib / Cc / Rz
test_conditions.temperature_c
test_conditions.vdd_v
test_conditions.input_amplitude_v
test_conditions.load_capacitance_f
```

每个字段记录：

```text
value
unit
evidence_ids
source_type: direct / inferred / manual / missing
status
note
conflicts
```

规则：

- `direct` 只能引用 `paper_direct`。
- `manual` 只能引用 `manual`。
- `inferred` 必须写明推断依据。
- 有值但没有证据编号会失败。
- 引用不存在的证据编号会失败。
- 冲突值不能由 LLM 自行选择解决。
- 有值但单位族错误会失败。

## LLM provider

支持：

```text
codex          使用本机 codex exec，并强制 JSON Schema
openai         使用 OpenAI 兼容 Chat Completions HTTPS 接口
fixture        仅用于离线测试
```

OpenAI 配置示例：

```json
{
  "endpoint": "https://example.com/v1/chat/completions",
  "model": "model-name",
  "api_key_env": "MODEL_API_KEY",
  "timeout_s": 600
}
```

密钥只从环境变量读取，不写入任务文件或仓库。

## 任务目录与追溯

每个任务使用独立目录：

```text
runs/<task-id>/
├── state.json
├── input/
├── llm/
├── review/
├── build/
├── run/
├── output/
└── report/
```

`state.json` 记录：

- 各阶段状态
- 命令
- 返回码
- 产物路径、大小和 SHA256
- 停止原因

`runs/` 默认被 Git 忽略。对外提交时只保留经过审核的脱敏报告和摘要。

## 旧结果隔离

下游继续复用 `tools/repro/repro_cli.py`：

- 旧 `metrics.json` 和 `run_manifest.json` 会先备份。
- runner 必须生成新文件。
- 校验文件时间、manifest 状态、参数一致性和结果新鲜度。
- 有内嵌 AC 曲线时不再调用外部 `psf` 导出。
- 没有新结果时直接失败，不复用旧指标。

## 测试

```bash
python -m unittest discover -s tools/paper_repro/tests -v
python -m unittest discover -s tools/repro/tests -v
python -m unittest discover -s harness/tests -v
```

Windows PowerShell 建议设置：

```powershell
$env:PYTHONUTF8 = "1"
$env:PYTHONIOENCODING = "utf-8"
```
## Harness v0.2 case-driven commands

```bash
python tools/paper_repro/paper_repro.py start --case-config tools/paper_repro/examples/cases/tc2_stage/case.json
python tools/paper_repro/paper_repro.py continue --task-dir tools/paper_repro/runs/<task-id> --confirmation tools/paper_repro/runs/<task-id>/review/confirmation.json
python tools/paper_repro/paper_repro.py status --task-dir tools/paper_repro/runs/<task-id>
```

Case-driven v0.2 details are in `docs/reproduction/harness-v0.2-20261125/README.md`.

## Closed-loop repair comparison (2026-11-26)

The TC2_stage closed-loop experiment is implemented in `closed_loop_eval.py`.
It prepares six independent case configurations, drives the existing
`start / continue` commands, records every real LLM and Spectre call, and
exports a sanitized case-level result package.

```bash
python3 tools/paper_repro/closed_loop_eval.py prepare \
  --runs-dir /home/DataTransfer/RFRL39_AgentHarness/closed_loop_eval_20261126 \
  --lab-config /home/DataTransfer/RFRL39_AgentHarness/restricted/lab_config.json \
  --baseline /home/DataTransfer/RFRL39_AgentHarness/evidence_1123/real_curve_bundle/direct_run_1_metrics.json \
  --llm-config /home/DataTransfer/RFRL39_AgentHarness/restricted/llm_config.json

python3 tools/paper_repro/closed_loop_eval.py run \
  --runs-dir /home/DataTransfer/RFRL39_AgentHarness/closed_loop_eval_20261126

python3 tools/paper_repro/closed_loop_eval.py report \
  --runs-dir /home/DataTransfer/RFRL39_AgentHarness/closed_loop_eval_20261126 \
  --export-dir /home/DataTransfer/RFRL39_AgentHarness/closed_loop_eval_20261126_sanitized
```

See `docs/reproduction/closed-loop-eval-20261126/README.md` for the matrix,
budgets, checks and limitations.
