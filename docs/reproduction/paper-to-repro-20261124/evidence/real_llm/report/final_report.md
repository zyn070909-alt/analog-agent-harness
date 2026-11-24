# 论文材料到复现流程报告

- 任务目录：`tools\paper_repro\runs\tc2_stage_real_llm_20261124`
- 总体状态：`completed`
- 停止原因：`completed`
- 工作模式：`regression`

## 一、候选规格与来源

| 字段 | 候选值 | 单位 | 来源类型 | 证据编号 | 状态 |
|---|---:|---|---|---|---|
| `model.name` | `smic11mmrf_1233` | `` | `manual` | `M002` | `extracted` |
| `model.corner` | `tt` | `` | `manual` | `M002` | `extracted` |
| `dimensions.W1` | `24.8u` | `m` | `manual` | `M001` | `extracted` |
| `dimensions.W2` | `124u` | `m` | `manual` | `M001` | `extracted` |
| `dimensions.L1` | `1u` | `m` | `manual` | `M001` | `extracted` |
| `dimensions.L2` | `1u` | `m` | `manual` | `M001` | `extracted` |
| `bias.Ib` | `1u` | `A` | `direct` | `E004` | `extracted` |
| `bias.Cc` | `1.2p` | `F` | `manual` | `M001` | `extracted` |
| `bias.Rz` | `650` | `ohm` | `manual` | `M001` | `extracted` |
| `test_conditions.temperature_c` | `27` | `degC` | `manual` | `M002` | `extracted` |
| `test_conditions.vdd_v` | `3.3` | `V` | `direct` | `E004` | `extracted` |
| `test_conditions.input_amplitude_v` | `1` | `V` | `manual` | `M002` | `extracted` |
| `test_conditions.load_capacitance_f` | `4p` | `F` | `direct` | `E004` | `extracted` |

## 二、人工确认

- 确认文件版本：`1.0`
- 确认人：`LOCAL-TEST-ONLY`
- 确认时间：`2026-11-24T00:00:00+08:00`
- 确认来源：`Local integration fixture; not a real human approval`
- 候选规格哈希：`7152fe340ade6692618dbd10b6561a67ca656f99779cdf11dc8bc4e746b798c0`

> 警告：本次确认是本地集成测试替身，不是实际人工批准。

### 确认内容

| 字段 | 决策 | 值 | 单位 | 来源 |
|---|---|---:|---|---|
| `model.name` | `accept` | `smic11mmrf_1233` | `` | `Local integration fixture` |
| `model.corner` | `accept` | `tt` | `` | `Local integration fixture` |
| `dimensions.W1` | `accept` | `24.8u` | `m` | `Local integration fixture` |
| `dimensions.W2` | `accept` | `124u` | `m` | `Local integration fixture` |
| `dimensions.L1` | `accept` | `1u` | `m` | `Local integration fixture` |
| `dimensions.L2` | `accept` | `1u` | `m` | `Local integration fixture` |
| `bias.Ib` | `accept` | `1u` | `A` | `Local integration fixture` |
| `bias.Cc` | `accept` | `1.2p` | `F` | `Local integration fixture` |
| `bias.Rz` | `accept` | `650` | `ohm` | `Local integration fixture` |
| `test_conditions.temperature_c` | `accept` | `27` | `degC` | `Local integration fixture` |
| `test_conditions.vdd_v` | `accept` | `3.3` | `V` | `Local integration fixture` |
| `test_conditions.input_amplitude_v` | `accept` | `1` | `V` | `Local integration fixture` |
| `test_conditions.load_capacitance_f` | `accept` | `4p` | `F` | `Local integration fixture` |

## 三、模板构建

- 构建器：`paper-repro-mock-template-builder`
- 模板：`tc2_stage_mock@0.1`
- 构建状态：`success`
- 规格哈希：`a221fca98cca31f0d6f092f4550c4d419760496053d11306f3a899d7972de233`
- 运行环境：`desensitized`
- 真实 Spectre：`False`

### 构建文件

| 文件 | SHA256 |
|---|---|
| `circuit-interface/parameters.json` | `7c94fa26ddde9e072d5b0bb386d9bad47b39fa80edd02c1365c6986d34b8bac6` |
| `circuit-interface/netlist/input.scs` | `1163b508350dffc3ab048b5dfc6423fe2f2095e4dd39371450ca1f9e5d42a4ee` |
| `circuit-interface/run_once.py` | `30e49dd244741db68bb249e1f6bc214814aca63c50250c29b2f7319820a324ad` |
| `circuit-interface/.mock_metrics_template.json` | `382d0ad466dce4f1c974f89fc4ed7c56d3a43c70a51890e9c2349603c6fc3fd8` |

### 构建警告

- desensitized builder does not invoke Spectre or validate restricted model files

## 四、仿真与测量

- 运行模式：`regression`
- 设计适用性：`needs_review`
- runner 返回码：`0`

| 指标 | 结果 |
|---|---:|
| 低频平台增益 | 40.0 dB |
| 3 dB 带宽 | 1000000.0 Hz |
| UGF | 10000000.0 Hz |
| PM | 60.0 deg |
| 10 Hz 输入等效噪声 | 1.02e-06 V/sqrt(Hz) |

## 五、基准比较

| 指标 | 基准 | 新结果 | 绝对误差 | 状态 |
|---|---:|---:|---:|---|
| `gain_db` | 40.0 | 40.0 | 0.0 | `PASS` |
| `bw_hz` | 1000000.0 | 1000000.0 | 0.0 | `PASS` |
| `ugf_hz` | 10000000.0 | 10000000.0 | 0.0 | `PASS` |
| `pm_deg` | 60.0 | 60.0 | 0.0 | `PASS` |
| `noise` | 1e-06 | 1.02e-06 | 2.000000000000002e-08 | `PASS` |

- 总体比较状态：`PASS`

## 六、已知限制

- M8 饱和余量约为 -62.3157 mV
- M10 存在几何/模型范围告警，scale=0.9 的影响尚未确认
- 论文未直接给出逐管具体尺寸、模型版本、温度和完整测量口径
- 当前案例只用于流程回归，不能据此宣称设计适用性通过
- desensitized builder does not invoke Spectre or validate restricted model files
- 当前运行仅用于流程回归，设计适用性保持 `needs_review`，不自动判定通过。

## 七、阶段命令与返回码

- `evidence_validation`: status=`success`, return_code=`None`
- `llm_extraction`: status=`success`, return_code=`0`
  - command: `["codex", "exec", "-s", "read-only", "--skip-git-repo-check", "--ephemeral", "--color", "never", "--output-schema", "C:\\Users\\lenovo\\Desktop\\创新创业\\学习记录\\11.24\\analog-agent-harness\\tools\\paper_repro\\schemas\\extraction_result.schema.json", "--output-last-message", "C:\\Users\\lenovo\\Desktop\\创新创业\\学习记录\\11.24\\analog-agent-harness\\tools\\paper_repro\\runs\\tc2_stage_real_llm_20261124\\llm\\codex_last_message.json", "-C", "C:\\Users\\lenovo\\Desktop\\创新创业\\学习记录\\11.24\\analog-agent-harness", "-"]`
- `rule_validation`: status=`needs_review`, return_code=`None`
- `report`: status=`success`, return_code=`None`
- `confirmation`: status=`success`, return_code=`None`
- `template_build`: status=`success`, return_code=`0`
  - command: `["C:\\Users\\lenovo\\.cache\\codex-runtimes\\codex-primary-runtime\\dependencies\\python\\python.exe", "C:\\Users\\lenovo\\Desktop\\创新创业\\学习记录\\11.24\\analog-agent-harness\\tools\\paper_repro\\examples\\mock_template_builder.py", "--spec", "C:\\Users\\lenovo\\Desktop\\创新创业\\学习记录\\11.24\\analog-agent-harness\\tools\\paper_repro\\runs\\tc2_stage_real_llm_20261124\\review\\confirmed_spec.json", "--task-dir", "C:\\Users\\lenovo\\Desktop\\创新创业\\学习记录\\11.24\\analog-agent-harness\\tools\\paper_repro\\runs\\tc2_stage_real_llm_20261124\\build\\task", "--lab-config", "C:\\Users\\lenovo\\Desktop\\创新创业\\学习记录\\11.24\\analog-agent-harness\\tools\\paper_repro\\examples\\lab_config.example.json"]`
- `simulation`: status=`success`, return_code=`0`
  - command: `["C:\\Users\\lenovo\\.cache\\codex-runtimes\\codex-primary-runtime\\dependencies\\python\\python.exe", "C:\\Users\\lenovo\\Desktop\\创新创业\\学习记录\\11.24\\analog-agent-harness\\tools\\paper_repro\\runs\\tc2_stage_real_llm_20261124\\build\\task\\circuit-interface\\run_once.py"]`
- `measurement`: status=`success`, return_code=`0`
- `comparison`: status=`success`, return_code=`0`

## 八、停止原因

`completed`
