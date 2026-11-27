# 2026-11-27 展示操作顺序

## 1. 版本与环境

打开/展示：

```text
<REDACTED_PATH>
```

说明：

```text
统一提交：92790934a75c6ba16a0268704711f63aa8a5f52e
本机测试：91/91 PASS
证据哈希：88/88 PASS
```

## 2. 三案例汇总

打开：

```text
<REDACTED_PATH>
```

说明：

- TC2_stage：new_run PASS，5/5；
- Miller 4.3.2：new_run PASS，5/5；
- 共源级 4.3.1：new_run PASS，1/1；
- 三个案例均有真实 AI 提取记录；
- fixture 调用为 0。

## 3. TC2 连续流程

依次打开：

```text
stage_delivery_20261127_runs/tasks/tc2_stage/task_record.json
stage_delivery_20261127_runs/tasks/tc2_stage/calls.jsonl
stage_delivery_20261127_runs/tasks/tc2_stage/build/build_check.json
stage_delivery_20261127_runs/tasks/tc2_stage/run/run_result.json
stage_delivery_20261127_runs/tasks/tc2_stage/output/comparison.json
stage_delivery_20261127_runs/tasks/tc2_stage/report/final_report.md
```

讲解顺序：

```text
真实 AI 提取
→ 人工确认
→ 模板构建
→ 真实 Spectre
→ 五项指标比较
→ 最终报告
```

## 4. Miller 4.3.2

打开：

```text
stage_delivery_20261127_runs/tasks/miller_4_3_2/output/comparison.json
stage_delivery_20261127_runs/tasks/miller_4_3_2/report/final_report.md
```

强调：

- 独立固定网表；
- STB loop gain 与 noise；
- baseline provisional；
- 图 4-15 对应关系仍待确认。

## 5. 共源级 4.3.1

打开：

```text
stage_delivery_20261127_runs/tasks/diode_load_cs_4_3_1/build/task/parameter_readback.json
stage_delivery_20261127_runs/tasks/diode_load_cs_4_3_1/run/run_result.json
stage_delivery_20261127_runs/tasks/diode_load_cs_4_3_1/output/comparison.json
```

强调：

- 1 Hz gain baseline = 5.031109796210523 dB；
- abs_error = 0；
- 参数回读 8/8 success；
- 本轮 PSF 来源为 `spectre-run.f0tlqjsi/psf_python`；
- 不要求 PM。

## 6. 故障对照

打开：

```text
stage_delivery_20261127_fault_eval/RESULTS.md
```

说明：

- 正常：两种模式均完成；
- Cc 错误：无修复在仿真前停止，有修复后完成；
- 模型路径错误：无修复在仿真前停止，有修复后完成；
- 六任务共真实 LLM 8 次、Spectre 4 次、fixture 0；
- `all_checks_pass=true`。

如需展示诊断细节，打开：

```text
stage_delivery_20261127_fault_eval/tasks/cc_error__repair_enabled/diagnosis/
stage_delivery_20261127_fault_eval/tasks/model_path_error__repair_enabled/diagnosis/
```

补充说明时间口径：实验实际执行于 2026-11-26 19:09-19:35 CST，11 月 27 日为交付和展示日期。

补充说明设置调整：模型路径闭环任务在 setup confirmation 阶段曾因 AI 提取缺少 W1、W2、L1、L2 和 Cc 而停止。19:34:50 CST 从本轮已确认的 TC2 新任务 `confirmed_spec.json` 补齐并继续。这属于设置阶段调整，不是诊断执行后的人工干预；展示时不要笼统宣称全程无人干预。

## 7. 限制

最后说明：

- `design_suitability_status=needs_review`；
- 不是论文全部实验复现；
- 不是自动参数优化；
- 不是任意电路自动设计；
- 原始模型、网表、PSF、许可证与密钥均留在实验室。
