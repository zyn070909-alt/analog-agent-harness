# 叶柳规格与模板审核记录

- 审核状态：`pending`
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

- [ ] 接受当前 `paper-repro-fallback-template-builder`
- [ ] 或要求替换为叶柳正式模板构建器

## 三、审核结论

请填写：

```text
审核人：
审核时间：
审核版本：
审核结论：accept / accept_with_conditions / reject
审核意见：
```

## 四、边界

本次审核只确认“用于当前流程回归”的规格和模板，不代表设计适用性通过，也不代表 M8/M10/scale 问题已经解决。