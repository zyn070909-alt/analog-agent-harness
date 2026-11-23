# 本地集成验证报告

> 后续已在 VM 完成真实 Spectre 联调，见 `real_integration_report.md`。真实联调技术结果为 PASS，设计适用性仍为 `needs_review`。

- 日期：2026-11-24
- 分支：`feat/paper-to-repro-20261124`
- 基线快照：`codex/harness-v01@3becf96`
- 结论：**本地流程集成通过；真实 Spectre 与正式模板构建器联调未执行**
- 设计适用性：`needs_review`

## 一、验证范围

已实际执行：

```text
论文证据包
→ 真实 LLM 抽取
→ 规则校验
→ 本地测试确认文件
→ 脱敏模板构建
→ 脱敏 runner
→ AC/噪声指标提取
→ 基准比较
→ 最终报告
```

未执行：

- 叶柳正式 TC2_stage 模板构建器。
- 实验室真实 Spectre。
- 真实人工批准。
- 与叶柳的实验室联调。

## 二、真实 LLM 抽取

执行命令：

```bash
python tools/paper_repro/paper_repro.py extract \
  --evidence tools/paper_repro/examples/tc2_stage.evidence.json \
  --spec-template tools/paper_repro/examples/tc2_stage.base_spec.json \
  --runs-dir tools/paper_repro/runs \
  --task-dir tools/paper_repro/runs/tc2_stage_real_llm_20261124 \
  --llm-provider codex
```

结果：

```text
LLM provider: codex exec
Provider return code: 0
抽取字段: 13
缺失字段: 0
无效字段: 0
未解决冲突: 0
状态: ok
```

字段来源：

- 论文直接：`bias.Ib`、`test_conditions.vdd_v`、`test_conditions.load_capacitance_f`
- 人工补充：模型、corner、具体尺寸、`Cc`、`Rz`、温度和输入幅度

关键文件哈希：

```text
4aff5f7f8f50387941a7a98ad7b370ad1d3bc34e45c9cd927493ac60b46e778a  tc2_stage.evidence.json
2a7eacd98f8b76d9192a6c9ef4cd967ba1a922b6a125a4cd2971a2ef008fcaeb  tc2_stage.base_spec.json
b979269282de1731d3e944c1c494648fc340e28417e3fef786c10acb95313a2b  codex_last_message.json
7152fe340ade6692618dbd10b6561a67ca656f99779cdf11dc8bc4e746b798c0  candidate_spec.json
a221fca98cca31f0d6f092f4550c4d419760496053d11306f3a899d7972de233  confirmed_spec.json
```

## 三、人工确认

本次确认文件明确标记：

```text
confirmer = LOCAL-TEST-ONLY
source = Local integration fixture; not a real human approval
```

因此：

- 该确认只证明“确认后可以继续运行”的技术链路。
- 不构成叶柳或设计负责人对论文规格的正式确认。
- 正式运行必须使用真实确认人和真实确认来源重新生成 `confirmed_spec.json`。

## 四、脱敏模板构建

构建器：

```text
tools/paper_repro/examples/mock_template_builder.py
```

构建结果：

- 独立任务目录创建成功。
- 确认规格哈希绑定成功。
- 生成 `parameters.json`、`input.scs`、`run_once.py`、构建清单。
- 4 个生成文件哈希校验通过。
- 模型路径来自 `lab_config.example.json`，未写入通用代码。
- 构建器明确标记：

```text
environment.mode = desensitized
environment.real_spectre = false
```

## 五、仿真与比较

runner：

```text
tools/paper_repro/runs/tc2_stage_real_llm_20261124/build/task/circuit-interface/run_once.py
```

结果：

```text
runner return code = 0
result freshness = success
parameter consistency = success
metrics status = ok
comparison = PASS
design suitability = needs_review
```

脱敏指标：

| 指标 | 结果 |
|---|---:|
| 低频平台增益 | 40.0 dB |
| 3 dB 带宽 | 1,000,000 Hz |
| UGF | 10,000,000 Hz |
| PM | 60 deg |
| 10 Hz 输入等效噪声 | 1.02e-6 V/sqrt(Hz) |

这些数值来自脱敏 fixture，**不是 TC2_stage 的真实 Spectre 结果**。

## 六、测试结果

```text
tools/paper_repro: 12/12 PASS
tools/repro:       17/17 PASS
harness:            9/9 PASS
```

覆盖：

- 删除必需证据进入 `needs_review`
- 伪造证据编号被拒绝
- 确认文件哈希不匹配被拒绝
- 人工确认后继续运行
- 旧结果备份且不复用
- runner 无新结果时失败
- 回归模式保持设计适用性 `needs_review`
- 内嵌 AC 曲线不触发外部 PSF 导出

## 七、当前阻塞和下一步

1. 叶柳按 `template_interface.md` 交付正式模板构建器。
2. 在实验室提供真实模型路径、网表、Spectre、Slurm 和许可证。
3. 由实际确认人填写确认文件。
4. 使用正式 builder 和实验室 runner 执行一次真实联调。
5. 真实运行前保留当前本地提交和基线标签，确保可以回滚。