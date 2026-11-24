# 论文材料到复现流程报告

- 任务目录：`/home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/real-integration-v2`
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
| `test_conditions.input_amplitude_v` | `1.0` | `V` | `manual` | `M002` | `extracted` |
| `test_conditions.load_capacitance_f` | `4p` | `F` | `direct` | `E004` | `extracted` |

## 二、人工确认

- 确认文件版本：`1.0`
- 确认人：`LOCAL-TEST-ONLY`
- 确认时间：`2026-11-23T15:40:10+00:00`
- 确认来源：`VM real Spectre integration dry run; not final human approval`
- 候选规格哈希：`28c98958e79fcffefe2ddb3b2bfa28ca838728e2c9ff86db8f4b01d8f2e12f15`

> 警告：本次确认是本地集成测试替身，不是实际人工批准。

### 确认内容

| 字段 | 决策 | 值 | 单位 | 来源 |
|---|---|---:|---|---|
| `model.name` | `accept` | `smic11mmrf_1233` | `` | `VM integration dry run` |
| `model.corner` | `accept` | `tt` | `` | `VM integration dry run` |
| `dimensions.W1` | `accept` | `24.8u` | `m` | `VM integration dry run` |
| `dimensions.W2` | `accept` | `124u` | `m` | `VM integration dry run` |
| `dimensions.L1` | `accept` | `1u` | `m` | `VM integration dry run` |
| `dimensions.L2` | `accept` | `1u` | `m` | `VM integration dry run` |
| `bias.Ib` | `accept` | `1u` | `A` | `VM integration dry run` |
| `bias.Cc` | `accept` | `1.2p` | `F` | `VM integration dry run` |
| `bias.Rz` | `accept` | `650` | `ohm` | `VM integration dry run` |
| `test_conditions.temperature_c` | `accept` | `27` | `degC` | `VM integration dry run` |
| `test_conditions.vdd_v` | `accept` | `3.3` | `V` | `VM integration dry run` |
| `test_conditions.input_amplitude_v` | `accept` | `1.0` | `V` | `VM integration dry run` |
| `test_conditions.load_capacitance_f` | `accept` | `4p` | `F` | `VM integration dry run` |

## 三、模板构建

- 构建器：`paper-repro-fallback-template-builder`
- 模板：`tc2_stage_existing_template@2026-11-23`
- 构建状态：`success`
- 规格哈希：`7f856d32824c715ee8b47eaba232f89795620073f5314932ae5a5e10464c898a`
- 运行环境：`existing_lab_template_copy`
- 真实 Spectre：`True`

### 构建文件

| 文件 | SHA256 |
|---|---|
| `circuit-interface/extract_metrics.py` | `584156a6069027372f8f58d284ec723cb2c1c162499f19ce503167386639b460` |
| `circuit-interface/netlist/ade_e.scs` | `7678f5503e84283f438222ac1cd522442d3e5576f767efe055caf1c8a38073c4` |
| `circuit-interface/netlist/input.ahdlSimDB/.1654f6ccd7a71fbba9deca9864ba2c2d.Linux-64.dep` | `3690284dd94120b1f2ee03b9073be5524d368ba08a8415a5d0f700aeabd77ea6` |
| `circuit-interface/netlist/input.ahdlSimDB/.740fe8441d5124c2a4b0e3772e9b06a8.Linux-64.dep` | `a11e69a72632d4aa57457b48b1d06dc81bc70d92faf67d2fdb828f0a72a06f76` |
| `circuit-interface/netlist/input.ahdlSimDB/.f4d66a2dc2cc66541ca630bd6b72239b.Linux-64.dep` | `5ffcad98216a8491d933122271638179cda49f164ee5e3737b6facd58721230d` |
| `circuit-interface/netlist/input.scs` | `c22106f4b958d40ed64d70246c38886bca1bd5130178971fe6f568266239ce60` |
| `circuit-interface/netlist/input.scs.bak` | `5e19eef9ae8fc261ff73abcb522425774ec0a88efdec412c62097d8517031a1c` |
| `circuit-interface/netlist/input_before_joint_20260911.scs` | `5e19eef9ae8fc261ff73abcb522425774ec0a88efdec412c62097d8517031a1c` |
| `circuit-interface/netlist/input_wp_20261121.scs` | `a3ccd79f1f9c7e6bf430f93688e848a81c5d3596dd393558790317b5f202213c` |
| `circuit-interface/netlist/spectre.dc` | `31731e5616c767a24a5e45ad3cc3369ffa7cf96f895ec43164decc7d238f5d24` |
| `circuit-interface/parameters.json` | `eeca4dc504bd6416fdefb7baf2896e1e5394a778c8a77ca2834cdd1eb3f2f051` |
| `circuit-interface/repro_runtime_spec.json` | `c325dbc341eb7f8ae703fc8091e35490f0c471c617122c589baf8fc1408adf92` |
| `circuit-interface/run_once.py` | `215ca6503292fd70f7ab7b340bb26591b4a01e7dcb3e4dea9325a57c5c352b7f` |
| `circuit-interface/run_simulation.py` | `f5176b2b05a94e46548aa48ab433ff1fc6034f865edc0c9a499fe7344ab37f04` |
| `circuit-interface/tc2_stage.integration_spec.json` | `66b5a228d1dccef4eaaaaba103475236a79b8f7e6bbf44ecf66e880eea4e4ede` |
| `circuit-interface/update_params.py` | `68d2a4af38672adad1f45093ce1234938c0a02dab9dcd5d8f84682bffab7e0e4` |

### 构建警告

- The task directory contains a copy of restricted lab template files; do not commit it.

## 四、仿真与测量

- 运行模式：`regression`
- 设计适用性：`needs_review`
- runner 返回码：`0`

| 指标 | 结果 |
|---|---:|
| 低频平台增益 | 111.58646998099722 dB |
| 3 dB 带宽 | 43.427437437229216 Hz |
| UGF | 13666578.533096895 Hz |
| PM | 44.745805116538946 deg |
| 10 Hz 输入等效噪声 | 1.78929e-06 V/sqrt(Hz) |

## 五、基准比较

| 指标 | 基准 | 新结果 | 绝对误差 | 状态 |
|---|---:|---:|---:|---|
| `gain_db` | 111.5634724442971 | 111.58646998099722 | 0.022997536700117394 | `PASS` |
| `bw_hz` | 43.390505988123834 | 43.427437437229216 | 0.036931449105381375 | `PASS` |
| `ugf_hz` | 13636067.385137005 | 13666578.533096895 | 30511.147959889844 | `PASS` |
| `pm_deg` | 44.69974673585827 | 44.745805116538946 | 0.04605838068067669 | `PASS` |
| `noise` | 1.78929e-06 | 1.78929e-06 | 0.0 | `PASS` |

- 总体比较状态：`PASS`

## 六、已知限制

- M8 饱和余量约为 -62.3157 mV
- M10 存在几何/模型范围告警，scale=0.9 的影响尚未确认
- 论文未直接给出逐管具体尺寸、模型版本、温度和完整测量口径
- 当前案例只用于流程回归，不能据此宣称设计适用性通过
- The task directory contains a copy of restricted lab template files; do not commit it.
- 当前运行仅用于流程回归，设计适用性保持 `needs_review`，不自动判定通过。

## 七、阶段命令与返回码

- `evidence_validation`: status=`success`, return_code=`None`
- `llm_extraction`: status=`success`, return_code=`0`
- `rule_validation`: status=`needs_review`, return_code=`None`
- `report`: status=`success`, return_code=`None`
- `confirmation`: status=`success`, return_code=`None`
- `template_build`: status=`success`, return_code=`0`
  - command: `["/opt/mentor/v2023.2_16.9/aoi_cal_2023.2_16.9/pkgs/icv_python/asp/bin/python3", "/home/DataTransfer/RFRL39_AgentHarness/paper-repro-vm-20261124-v2/analog-agent-harness/tools/paper_repro/examples/fallback_template_builder.py", "--spec", "/home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/real-integration-v2/review/confirmed_spec.json", "--task-dir", "/home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/real-integration-v2/build/task", "--lab-config", "/home/DataTransfer/RFRL39_AgentHarness/restricted/lab_config.json"]`
- `simulation`: status=`success`, return_code=`0`
  - command: `["/opt/mentor/v2023.2_16.9/aoi_cal_2023.2_16.9/pkgs/icv_python/asp/bin/python3", "/home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/real-integration-v2/build/task/circuit-interface/run_once.py"]`
- `measurement`: status=`success`, return_code=`0`
- `comparison`: status=`success`, return_code=`0`

## 八、停止原因

`completed`
