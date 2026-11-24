# TC2_stage 模板构建接口说明 v0.1

## 一、职责

模板构建器接收人工确认后的统一规格，在独立任务目录中生成或配置 TC2_stage 电路与 Testbench。

模板构建器负责：

- 应用已确认的器件尺寸、`Ib`、`Cc`、`Rz`、`VDD`、`CL`、温度和激励。
- 器件尺寸必须先统一转换为 SI 值再写入网表；`24.8 um` 应写为 `2.48e-05`，不能写为 `24.8`。
- 配置 AC/noise 扫描。
- 使用实验室本地配置解析模型路径。
- 检查连接、模型引用和参数是否与规格一致。
- 输出构建清单及文件哈希。

模板构建器不负责：

- LLM 调用。
- 人工确认判断。
- 复用旧仿真结果。
- 自动宣布设计适用性通过。

## 二、调用方式

```bash
python build_tc2_template.py \
  --spec /absolute/path/confirmed_spec.json \
  --task-dir /absolute/path/new_task_dir \
  --lab-config /absolute/path/local_lab_config.json
```

## 三、输入

### 统一规格

必须来自人工确认流程，关键字段的 `confirmed` 必须为 `true`。

最低字段：

```text
model.name
model.corner
dimensions.W1 / W2 / L1 / L2
bias.Ib / Cc / Rz
test_conditions.temperature_c
test_conditions.vdd_v
test_conditions.input_amplitude_v
test_conditions.load_capacitance_f
sweep.ac.start_hz / stop_hz / points_per_decade
sweep.noise.start_hz / stop_hz / points_per_decade
```

如果模板需要更多字段，应扩展统一规格，不得另建不兼容格式。

### 任务目录

- 必须是新目录或空目录。
- 已存在非空目录时拒绝覆盖。
- 只能写入该任务目录。

### 实验室本地配置

至少提供：

```json
{
  "lab_config_id": "local-example",
  "model_root": "/path/to/restricted/pdk",
  "model_library": "smic11mmrf_1233",
  "corner_section": "tt"
}
```

真实模型路径、受限网表和完整日志不得提交到仓库。

## 四、输出

```text
task-dir/
├── circuit-interface/
│   ├── parameters.json
│   ├── netlist/input.scs
│   └── run_once.py
└── build_manifest.json
```

`build_manifest.json` 最低结构：

```json
{
  "schema_version": "1.0",
  "status": "success",
  "template_id": "tc2_stage",
  "template_version": "0.1",
  "builder_name": "ye-liu-template-builder",
  "spec_sha256": "...",
  "lab_config_sha256": "...",
  "applied_fields": {},
  "rejected_fields": [],
  "fixed_connections": [],
  "generated_files": [
    {"path": "circuit-interface/netlist/input.scs", "sha256": "..."}
  ],
  "checks": [
    {"name": "parameter_consistency", "status": "success"},
    {"name": "model_reference", "status": "success"},
    {"name": "template_connection", "status": "success"}
  ],
  "run": {
    "workdir": "circuit-interface",
    "runner": "circuit-interface/run_once.py"
  },
  "warnings": []
}
```

## 五、失败规则

```text
0  构建成功
2  规格缺失、未确认、单位错误或包含不支持的字段
3  模板生成失败或一致性检查失败
```

要求：

- 不支持字段必须在写入前拒绝。
- 不能只检查字段而不实际应用。
- 失败时不能留下可被误认为成功的目录。
- 构建清单哈希不匹配时，编排层必须终止。

## 六、当前实现状态

- `tools/paper_repro/examples/mock_template_builder.py`：脱敏测试替身，用于单元测试。
- `tools/paper_repro/examples/fallback_template_builder.py`：基于现有 `dense_integration_1123` 的最小适配器，复制模板、清理旧结果、写入确认规格并生成构建清单。
- 本分支交付 `tools/paper_repro/build_tc2_template.py`。它沿用统一输入输出契约，已用于 TC2_stage 的真实 Spectre 回归联调。