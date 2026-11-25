# 叶柳规格与模板审核记录

- 审核状态：`accept_with_conditions`
- 审核目的：确认本轮结果可用于当前流程回归
- 审核范围：规格字段、字段来源、模板接口、参数映射和测试口径
- 不要求重新解决已经保留的 M8、M10、scale 等模型限制

## 一、审核输入

- 证据包：`tools/paper_repro/examples/tc2_stage.evidence.json`
- 字段来源表：`field_sources.md`
- 统一规格模板：`tools/paper_repro/examples/tc2_stage.base_spec.json`
- 模板接口：`template_interface.md`
- 真实 LLM 抽取证据：`evidence/real_llm/`
- 真实 Spectre 联调证据：`evidence/real_integration_v2/`
- 真实联调报告：`real_integration_report.md`

## 二、需要叶柳确认的内容

### 1. 规格字段

- [ ] `model.name`
- [ ] `model.corner`
- [ ] `dimensions.W1/W2/L1/L2`
- [ ] `bias.Ib/Cc/Rz`
- [ ] `test_conditions.temperature_c`
- [ ] `test_conditions.vdd_v`
- [ ] `test_conditions.input_amplitude_v`
- [ ] `test_conditions.load_capacitance_f`

### 2. 字段来源

- [ ] 论文直接值与论文证据编号对应
- [ ] 人工补充值没有被写成论文直接值
- [ ] 缺失或保留项已标明
- [ ] 没有使用现有网表值冒充论文直接值

### 3. 模板与参数映射

- [ ] `temperature -> parameters temperature`
- [ ] `VDD -> V0.dc`
- [ ] `CL -> C1.c`
- [ ] `input_amplitude_v -> V1.mag`
- [ ] `Ib/Cc/Rz -> parameters.json`
- [ ] `W1/W2/L1/L2 -> netlist parameters`
- [ ] AC/noise 扫描映射
- [ ] 模型库和 corner 引用

### 4. 当前设计限制

- [ ] M8 饱和余量约 -62.3157 mV 可作为当前流程回归基准保留
- [ ] M10 几何/模型范围告警已记录
- [ ] scale=0.9 的影响已记录
- [ ] 输入幅度允许偏差容差已有处理口径

### 5. 模板实现归属

- [x] 接受正式构建器 `tools/paper_repro/build_tc2_template.py` 用于当前流程回归

## 三、审核结论

- 审核人：叶柳
- 审核时间：2026-11-25 15:01:54（北京时间）
- 审核版本：`05e598719ce0736f0ee0a30e84c928e4657c0ce9`
- 审核结论：`accept_with_conditions`

1. 接受 TC2_stage 当前规格用于流程回归。`Ib`、`VDD`、`CL` 对应论文表 4-22（E004）。其余回归参数按 M001/M002 记录为人工补充，AC/noise 扫描和测量设置在来源表中标为 M004。
2. `v02-normal-real11` 的构建清单显示规格校验、参数一致性、尺寸映射、模型引用和 28 个实例的连接检查均通过。本次审核依据清单的汇总结果，参数写入值和扫频设置的逐项回读保留原检查状态。
3. 接受 Miller 作为独立 STB 回归案例。`miller-20261125-134104` 使用核验过的原样网表完成真实 Spectre 运行，五项基准比较通过。构建器、测量定义和基准均独立于 TC2。
4. 在最终提交上运行的自动测试通过。入口拒绝缺失基准的配置，两个案例互换基准时均无法通过比较。
5. 审核范围限于流程回归。保留 M8 饱和余量、M10 模型范围告警和 `scale` 影响等已知限制。Miller 基准仍为暂定，论文图 4-15 的对应关系及电路设计适用性仍待确认。

## 四、边界

本次审核只确认“用于当前流程回归”的规格和模板，不代表设计适用性通过，也不代表 M8/M10/scale 问题已经解决。

## 五、测试口径补充（fjx整理，待叶柳在 PR 确认）

- `05e5987` 独立复核：`paper_repro 27 + repro 18 = 45` 项；
- `952b602` 最终全量门禁：增加 `harness 9` 项，共 `54` 项；
- `faf0cd6` 和 `952b602` 都是文档/审核记录提交，未修改代码；
- 两组测试均全部通过；缺少 baseline 的配置会被拒绝，TC2/Miller 互换 baseline 均无法通过比较。
