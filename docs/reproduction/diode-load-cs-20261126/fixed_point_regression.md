# 图 4-8(a) 二极管负载共源放大器固定设计点回归

- 案例 ID：`diode_load_cs_4_3_1`
- 设计点来源：作者 Virtuoso 工程 `EDA_OP_test/CS_diodeload` 的导出网表
- 条件：`tt`、27 °C、3.3 V 供电、4 pF 负载，输入直流偏置 0.9 V
- 尺寸：M0、M1 的网表声明尺寸均为 W=2 µm、L=1 µm。Spectre 报告存在重复的 `scale` 定义，有效值未单独核实
- 测量：1 Hz，输入 `net2`，输出 `net1`，增益定义为 `20*log10(abs(Vout/Vin))`
- 运行口径：`start` 使用本地 fixture，`continue` 完成 1 次真实 Spectre 仿真，并从新生成的 PSF 提取指标

| 指标 | 人工直跑 | 统一入口复跑 | 绝对差 | 绝对容差 | 结果 |
|---|---:|---:|---:|---:|---|
| 1 Hz 增益（dB） | 5.031109796210523 | 5.031109796210523 | 0.0 | 0.0001 | PASS |

人工直跑在 1 Hz 的相位为 179.99995558875605°。基准比较只检查增益。
统一入口最终状态为 `completed`，确认、模板构建、仿真、测量和比较均成功。
本次验收覆盖固定设计点回归，设计适用性仍为 `needs_review`。

## 验证命令

- `python3 -m unittest discover -s tools/repro/tests -q`：18/18 通过
- `python3 -m unittest discover -s tools/paper_repro/tests -q`：33/33 通过

原始网表、模型路径、Spectre 日志和 PSF 留存在实验室。
