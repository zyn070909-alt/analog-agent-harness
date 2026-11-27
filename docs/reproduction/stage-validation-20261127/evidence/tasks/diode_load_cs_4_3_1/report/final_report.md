# 论文材料到复现流程报告

- 任务目录：`<REDACTED_PATH>`
- 总体状态：`completed`
- 停止原因：`completed`
- 工作模式：`regression`
- 案例：`diode_load_cs_4_3_1`
- 规格版本：`1.1`
- 构建器：`<REDACTED_PATH>`
- 基准：`<REDACTED_PATH>`

## 一、候选规格与来源

| 字段 | 候选值 | 单位 | 来源类型 | 证据编号 | 状态 |
|---|---:|---|---|---|---|
| `model.name` | `None` | `` | `missing` | `` | `needs_review` |
| `model.corner` | `None` | `` | `missing` | `` | `needs_review` |
| `dimensions.W0` | `None` | `` | `missing` | `` | `needs_review` |
| `dimensions.L0` | `None` | `` | `missing` | `` | `needs_review` |
| `dimensions.W1` | `None` | `` | `missing` | `` | `needs_review` |
| `dimensions.L1` | `None` | `` | `missing` | `` | `needs_review` |
| `bias.vin_dc_v` | `None` | `` | `missing` | `` | `needs_review` |
| `test_conditions.temperature_c` | `None` | `` | `missing` | `` | `needs_review` |
| `test_conditions.vdd_v` | `3.3` | `V` | `direct` | `E003` | `extracted` |
| `test_conditions.input_amplitude_v` | `None` | `` | `missing` | `` | `needs_review` |
| `test_conditions.load_capacitance_f` | `4e-12` | `F` | `direct` | `E003` | `extracted` |

### 规则校验未通过项

- `missing`: bias.vin_dc_v
- `missing`: dimensions.L0
- `missing`: dimensions.L1
- `missing`: dimensions.W0
- `missing`: dimensions.W1
- `missing`: model.corner
- `missing`: model.name
- `missing`: test_conditions.input_amplitude_v
- `missing`: test_conditions.temperature_c

## 二、人工确认

- 确认文件版本：`1.0`
- 确认人：`冯嘉轩`
- 确认时间：`2026-11-26T19:23:33+08:00`
- 确认来源：`2026-11-27 共源级4.3.1统一版本新任务；VDD/CL来自E003论文直接证据；尺寸、Vin和温度来自已审核固定设计点；仅比较1 Hz增益。`
- 候选规格哈希：`694e0cbd1805140159a271e5d1116a9ca30ee07ad443579211525de11834b574`

### 确认内容

| 字段 | 决策 | 值 | 单位 | 来源 |
|---|---|---:|---|---|
| `model.name` | `set` | `smic11mmrf_1233` | `` | `已审核共源级固定设计点：docs/reproduction/diode-load-cs-20261126/fixed_point_spec.example.json` |
| `model.corner` | `set` | `tt` | `` | `已审核共源级固定设计点：docs/reproduction/diode-load-cs-20261126/fixed_point_spec.example.json` |
| `dimensions.W0` | `set` | `2` | `um` | `已审核共源级固定设计点：docs/reproduction/diode-load-cs-20261126/fixed_point_spec.example.json` |
| `dimensions.L0` | `set` | `1` | `um` | `已审核共源级固定设计点：docs/reproduction/diode-load-cs-20261126/fixed_point_spec.example.json` |
| `dimensions.W1` | `set` | `2` | `um` | `已审核共源级固定设计点：docs/reproduction/diode-load-cs-20261126/fixed_point_spec.example.json` |
| `dimensions.L1` | `set` | `1` | `um` | `已审核共源级固定设计点：docs/reproduction/diode-load-cs-20261126/fixed_point_spec.example.json` |
| `bias.vin_dc_v` | `set` | `0.9` | `V` | `已审核共源级固定设计点：docs/reproduction/diode-load-cs-20261126/fixed_point_spec.example.json` |
| `test_conditions.temperature_c` | `set` | `27` | `degC` | `已审核共源级固定设计点：docs/reproduction/diode-load-cs-20261126/fixed_point_spec.example.json` |
| `test_conditions.vdd_v` | `accept` | `3.3` | `V` | `E003; paper_direct` |
| `test_conditions.input_amplitude_v` | `set` | `1` | `V` | `已审核共源级固定设计点：docs/reproduction/diode-load-cs-20261126/fixed_point_spec.example.json` |
| `test_conditions.load_capacitance_f` | `accept` | `4e-12` | `F` | `E003; paper_direct` |

## 三、模板构建

- 构建器：`None`
- 模板：`EDA_OP_test/CS_diodeload@None`
- 构建状态：`success`
- 规格哈希：`978e2c41ffa889091a87d37ed0bfaaf6e0e1add641cc109db1518a9727e9d700`
- 运行环境：`None`
- 真实 Spectre：`None`

### 构建文件

| 文件 | SHA256 |
|---|---|
| `circuit-interface/diode_cs_runtime.json` | `fd509ef606c9f9f2fb765166b1ad40ecd284fdd8878ec7b905470665e917b76c` |
| `circuit-interface/netlist/input.scs` | `e7b80e566e872546a1edcae70f8aa726830eff38a440f01d534941cee729f900` |
| `circuit-interface/parameters.json` | `2f726c75c6bae2cf151a541cdf62b1a701cdf33e60c02027128976bf6ad07a0d` |
| `circuit-interface/run_once.py` | `5d8b65a2af951207ff52455742302b75baa1909f02657bcd2538391387b00f81` |

### 构建警告

- Direct Spectre run reported repeated scale definitions.

## 四、仿真与测量

- 运行模式：`regression`
- 设计适用性：`needs_review`
- runner 返回码：`0`

| 指标 | 结果 |
|---|---:|
| 低频平台增益 | None dB |
| 3 dB 带宽 | None Hz |
| UGF | None Hz |
| PM | None deg |
| 10 Hz 输入等效噪声 | None V/sqrt(Hz) |

## 五、基准比较

| 指标 | 基准 | 新结果 | 绝对误差 | 状态 |
|---|---:|---:|---:|---|
| `gain_db` | 5.031109796210523 | 5.031109796210523 | 0.0 | `PASS` |

- 总体比较状态：`PASS`

## 六、已知限制

- 未记录额外限制。
- Direct Spectre run reported repeated scale definitions.
- 当前运行仅用于流程回归，设计适用性保持 `needs_review`，不自动判定通过。

## 七、阶段命令与返回码

- `evidence_validation`: status=`success`, return_code=`None`
- `llm_extraction`: status=`success`, return_code=`0`
- `rule_validation`: status=`needs_review`, return_code=`None`
- `report`: status=`success`, return_code=`None`
- `confirmation`: status=`success`, return_code=`None`
- `template_build`: status=`success`, return_code=`0`
  - command: `["<REDACTED_PATH>", "<REDACTED_PATH>", "--spec", "<REDACTED_PATH>", "--task-dir", "<REDACTED_PATH>", "--lab-config", "<REDACTED_PATH>"]`
- `diagnosis_or_finish`: status=`skipped`, return_code=`None`
- `simulation`: status=`success`, return_code=`0`
  - command: `["<REDACTED_PATH>", "<REDACTED_PATH>"]`
- `measurement`: status=`success`, return_code=`0`
- `comparison`: status=`success`, return_code=`0`

## 八、停止原因

`completed`
