# 论文材料到复现流程报告

- 任务目录：`<REDACTED_PATH>`
- 总体状态：`completed`
- 停止原因：`completed`
- 工作模式：`regression`
- 案例：`miller_4_3_2`
- 规格版本：`1.1`
- 构建器：`<REDACTED_PATH>`
- 基准：`<REDACTED_PATH>`

## 一、候选规格与来源

| 字段 | 候选值 | 单位 | 来源类型 | 证据编号 | 状态 |
|---|---:|---|---|---|---|
| `model.name` | `SMIC110 p33_mis_ckt/n33_mis_ckt` | `` | `manual` | `M002` | `extracted` |
| `model.corner` | `tt + mos_tt` | `` | `manual` | `M002` | `extracted` |
| `dimensions.W8` | `20` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.L8` | `20` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.W9` | `20` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.L9` | `20` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.W10` | `4` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.L10` | `0.35` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.W11` | `10` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.L11` | `5` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.W12` | `10` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.L12` | `5` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.W13` | `3` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.L13` | `1` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.W14` | `3` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.L14` | `1` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.W15` | `3` | `um` | `manual` | `M002` | `extracted` |
| `dimensions.L15` | `1` | `um` | `manual` | `M002` | `extracted` |
| `bias.Ib` | `2` | `uA` | `manual` | `M002` | `extracted` |
| `bias.Cc` | `7` | `pF` | `manual` | `M002` | `extracted` |
| `bias.Rz` | `3` | `kohm` | `manual` | `M002` | `extracted` |
| `test_conditions.temperature_c` | `27` | `degC` | `manual` | `M002` | `extracted` |
| `test_conditions.vdd_v` | `3.3` | `V` | `direct` | `E003` | `extracted` |
| `test_conditions.input_amplitude_v` | `1` | `V` | `manual` | `M002` | `extracted` |
| `test_conditions.load_capacitance_f` | `10` | `pF` | `direct` | `E003` | `extracted` |

## 二、人工确认

- 确认文件版本：`1.0`
- 确认人：`冯嘉轩`
- 确认时间：`2026-11-26T19:18:47+08:00`
- 确认来源：`2026-11-27 Miller 4.3.2统一版本新任务；固定网表、M002实验室补充；baseline为provisional且仅用于回归比较。`
- 候选规格哈希：`a447d3280d667006e5b50723ad097695a392f1834e8ca56f01793d5853759f3c`

### 确认内容

| 字段 | 决策 | 值 | 单位 | 来源 |
|---|---|---:|---|---|
| `model.name` | `accept` | `SMIC110 p33_mis_ckt/n33_mis_ckt` | `` | `M002; manual` |
| `model.corner` | `accept` | `tt + mos_tt` | `` | `M002; manual` |
| `dimensions.W8` | `accept` | `20` | `um` | `M002; manual` |
| `dimensions.L8` | `accept` | `20` | `um` | `M002; manual` |
| `dimensions.W9` | `accept` | `20` | `um` | `M002; manual` |
| `dimensions.L9` | `accept` | `20` | `um` | `M002; manual` |
| `dimensions.W10` | `accept` | `4` | `um` | `M002; manual` |
| `dimensions.L10` | `accept` | `0.35` | `um` | `M002; manual` |
| `dimensions.W11` | `accept` | `10` | `um` | `M002; manual` |
| `dimensions.L11` | `accept` | `5` | `um` | `M002; manual` |
| `dimensions.W12` | `accept` | `10` | `um` | `M002; manual` |
| `dimensions.L12` | `accept` | `5` | `um` | `M002; manual` |
| `dimensions.W13` | `accept` | `3` | `um` | `M002; manual` |
| `dimensions.L13` | `accept` | `1` | `um` | `M002; manual` |
| `dimensions.W14` | `accept` | `3` | `um` | `M002; manual` |
| `dimensions.L14` | `accept` | `1` | `um` | `M002; manual` |
| `dimensions.W15` | `accept` | `3` | `um` | `M002; manual` |
| `dimensions.L15` | `accept` | `1` | `um` | `M002; manual` |
| `bias.Ib` | `accept` | `2` | `uA` | `M002; manual` |
| `bias.Cc` | `accept` | `7` | `pF` | `M002; manual` |
| `bias.Rz` | `accept` | `3` | `kohm` | `M002; manual` |
| `test_conditions.temperature_c` | `accept` | `27` | `degC` | `M002; manual` |
| `test_conditions.vdd_v` | `accept` | `3.3` | `V` | `E003; direct` |
| `test_conditions.input_amplitude_v` | `accept` | `1` | `V` | `M002; manual` |
| `test_conditions.load_capacitance_f` | `accept` | `10` | `pF` | `E003; direct` |

## 三、模板构建

- 构建器：`None`
- 模板：`FBH_2024/TB_2stageOTA_SMC@None`
- 构建状态：`success`
- 规格哈希：`94979d19cdb2b5d0af50ced7f55b479ac60105aeb0c4269e63c23676c2aa6b16`
- 运行环境：`None`
- 真实 Spectre：`None`

### 构建文件

| 文件 | SHA256 |
|---|---|
| `circuit-interface/extract_miller_stb.py` | `1be99b4104e62da63c73db7094b7d9c4e6f8d3a1cc3f0284172df204e8f98881` |
| `circuit-interface/netlist/input.scs` | `7b80d3c95a6c55a69587f866e6b0bedcda48842217c85227d67ce383db2e4b54` |
| `circuit-interface/parameters.json` | `9494818d8ccc3404069c332670a26a7c608f391c9db6ea54929b743f3cbd3cff` |
| `circuit-interface/repro_runtime_spec.json` | `f2a5276082b42bf7b072d50c61b9b6a6507ef1700a26bb58dee53211acee3edd` |
| `circuit-interface/run_once.py` | `5b8c72d65ee397a74e8eb1669fffee61c3548a46aec443b28bae08c9168cad55` |

### 构建警告

- Provisional STB reference; Figure 4-15 correspondence is unverified.
- Original run reported CMI-2441 for I2.M10 and repeated scale definitions.

## 四、仿真与测量

- 运行模式：`regression`
- 设计适用性：`needs_review`
- runner 返回码：`0`

| 指标 | 结果 |
|---|---:|
| 1 Hz 环路增益 | 93.18529149383316 dB |
| 环路 −3 dB 带宽 | 349.73542906084214 Hz |
| 环路 0 dB 交越频率 | 8984190.0 Hz |
| PM | 60.9048 deg |
| 10 Hz 输入等效噪声 | 7.33869e-08 V/sqrt(Hz) |

## 五、基准比较

| 指标 | 基准 | 新结果 | 绝对误差 | 状态 |
|---|---:|---:|---:|---|
| `gain_db` | 93.19 | 93.18529149383316 | -0.004708506166835491 | `PASS` |
| `bw_hz` | 349.735 | 349.73542906084214 | 0.00042906084212290807 | `PASS` |
| `ugf_hz` | 8984190 | 8984190.0 | 0.0 | `PASS` |
| `pm_deg` | 60.9048 | 60.9048 | 0.0 | `PASS` |
| `noise` | 7.33869e-08 | 7.33869e-08 | 0.0 | `PASS` |

- 总体比较状态：`PASS`

## 六、已知限制

- 未记录额外限制。
- Provisional STB reference; Figure 4-15 correspondence is unverified.
- Original run reported CMI-2441 for I2.M10 and repeated scale definitions.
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
