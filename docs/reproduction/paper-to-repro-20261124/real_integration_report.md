# 真实 Spectre 联调报告

- 任务：TC2_stage 流程回归真实联调
- 任务目录标识：`real-integration-v2`
- 总体状态：`completed`
- 运行模式：`regression`
- 设计适用性：`needs_review`
- 构建器：`paper-repro-fallback-template-builder`
- 模板：`tc2_stage_existing_template@2026-11-23`
- 真实 Spectre：`True`
- runner 返回码：`0`
- 脱敏证据包 SHA256：`2e1204d637764f165d2cf74fae293bb140d683c21bd15b79a25fe4c24b744a77`

## 一、联调结论

真实 Spectre 运行、模板复制、参数写入、AC/noise 导出、指标提取和基准比较全部完成。

```text
template_build: success
simulation: success
measurement: success
comparison: PASS
overall_status: completed
design_suitability: needs_review
```

## 二、五项指标

| 指标 | 结果 |
|---|---:|
| 低频平台增益 | 111.58646998099722 dB |
| 3 dB 带宽 | 43.427437437229216 Hz |
| UGF | 13666578.533096895 Hz |
| PM | 44.745805116538946 deg |
| 10 Hz 输入等效噪声 | 1.78929e-06 V/sqrt(Hz) |

## 三、基准比较

| 指标 | 基准 | 新结果 | 绝对误差 | 状态 |
|---|---:|---:|---:|---|
| `gain_db` | 111.5634724442971 | 111.58646998099722 | 0.022997536700117394 | `PASS` |
| `bw_hz` | 43.390505988123834 | 43.427437437229216 | 0.036931449105381375 | `PASS` |
| `ugf_hz` | 13636067.385137005 | 13666578.533096895 | 30511.147959889844 | `PASS` |
| `pm_deg` | 44.69974673585827 | 44.745805116538946 | 0.04605838068067669 | `PASS` |
| `noise` | 1.78929e-06 | 1.78929e-06 | 0.0 | `PASS` |

- 总体比较：`PASS`

## 四、确认边界

- 确认文件版本：`1.0`
- 确认人：`LOCAL-TEST-ONLY`
- 确认时间：`2026-11-23T15:40:10+00:00`
- 确认来源：`VM real Spectre integration dry run; not final human approval`
- 这是 VM 真实 Spectre 集成测试，不是最终人工批准。

## 五、联调后修复

真实联调使用 `W1=24.8u, unit=m`，数值等价于 SI。联调完成后补充了统一 SI 写入修复：无论确认值采用 `24.8u/m`、`24.8/um` 还是 `2.48e-5/m`，都会写入 `2.48e-05`。回归测试已覆盖此场景。

## 六、已知限制

- M8 saturation margin is approximately -62.3157 mV
- M10 geometry/model range warning and scale=0.9 remain unresolved
- input amplitude tolerance is not finalized
- design suitability remains needs_review
- confirmation is LOCAL-TEST-ONLY, not a real human approval

## 七、正式验收状态

```text
技术联调：PASS
设计适用性：needs_review
正式人工确认：未完成
叶柳正式模板构建器：未交付，使用 fallback adapter
正式远端 PR：未创建
```
