# TC2_stage 构建一致性与回归联调

- 构建器 `ye-liu-template-builder`。
- 构建校验 `ok`。清单记录了 4 项尺寸修改、1 项固定连接记录和 5 项检查。
- 本次回放使用 fixture 作为抽取输入，经确认后使用真实 Spectre 仿真。
- `continue` 最终退出码为 `0`，最终状态为 `completed`。
- 设计适用性保持 `needs_review`。M8 饱和余量和 M10 模型范围告警仍待评估。

## 已应用字段

- `model.name`
- `model.corner`
- `dimensions.W1`
- `dimensions.W2`
- `dimensions.L1`
- `dimensions.L2`
- `bias.Ib`
- `bias.Cc`
- `bias.Rz`
- `test_conditions.temperature_c`
- `test_conditions.vdd_v`
- `test_conditions.input_amplitude_v`
- `test_conditions.load_capacitance_f`

## 构建清单校验结果

| 检查项 | 本次结果 |
|---|---|
| 规格校验 `spec_validation` | success |
| 参数一致性 `parameter_consistency` | success |
| 尺寸映射 `dimension_mapping` | success |
| 模型引用 `model_reference` | success |
| 模板连接 `template_connection` | success |

以上五项来自此前的真实 Spectre 回归联调。新增 `execution` 字段校验后，单独复测了 builder：

- 原确认规格构建成功，生成 `build_manifest.json`。
- 加入未知字段 `execution.unsupported_probe_field` 后，builder 返回 `2`，报告完整字段路径，且未创建构建目录。

## 实测指标与基准比较

| 指标 | 实测值 | 基准比较 |
|---|---:|---|
| 低频平台增益 | 111.58647 dB | PASS |
| 3 dB 带宽 | 43.42744 Hz | PASS |
| UGF | 13.66658 MHz | PASS |
| 相位裕度 | 44.74581° | PASS |
| 10 Hz 输入等效噪声 | 1.78929 µV/√Hz | PASS |

## 实验室原始证据的 SHA-256

最终报告保留了早先一次 `continue: failed` 的阶段记录。成功重试的仿真、测量和比较阶段均为 `success`，报告的最终停止原因为 `completed`。

- `build/task/build_manifest.json` `c1edecbc5cc7973fe39820721b4fd6a97eba27a3e256aa746772c52ec2d938da`
- `build/build_check.json` `297d3822df2c54ff510f32abab982148e5b561846767a4a6d0071e79566dc877`
- `report/final_report.md` `85a6c49e3aa724fc0002ad039f63b1348a1be7bb9971f9e67ee078735adeb4c7`
