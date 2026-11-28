# 统一版本三案例阶段验收归档

阶段交付证据验收通过：统一代码提交 `92790934a75c6ba16a0268704711f63aa8a5f52e` 覆盖 TC2、Miller、二极管负载共源级的固定设计点回归，以及 TC2 的有限故障修复对照。该结论依据交付记录核验，不包含审阅方独立重跑实验室 Spectre。

## 日期与执行归属

实验实际执行于 2026 年 11 月 26 日 19:09–19:35（Asia/Shanghai），11 月 27 日交付，11 月 28 日完成证据验收与归档。三案例本轮运行和确认人均为冯嘉轩；Miller、共源级为其代做，不归为叶柳本人执行。

## 验收结果

| 案例 | 真实 AI 成功调用记录 | Spectre 成功调用记录 | 指标复核 |
|---|---:|---:|---|
| TC2_stage | 1 | 1 | 5/5 PASS |
| Miller 4.3.2 | 1 | 1 | 5/5 PASS |
| 共源级 4.3.1 | 1 | 1 | 1/1 PASS |

三个案例 fixture 为 0。共源级九项字段由人工依据固定设计点补充，八项网表回读通过，结果指向本轮独立目录。Miller 与共源级运行器的来源哈希与统一代码匹配。

TC2 故障对照共六任务，记录 8 次真实 LLM、4 次 Spectre 调用。无修复的两项故障在仿真前停止，修复后的任务完成并通过五项比较。模型路径修复任务曾在 setup 阶段补齐五个字段，失败记录保留；运行中干预为 0 不能解释为整个任务全程无人干预。

## 文件入口

- [三案例汇总](evidence/summary.md)、[机器可读汇总](evidence/summary.json)
- [故障对照](evidence/fault_eval/RESULTS.md)、[设置调整说明](evidence/fault_eval/SETUP_ADJUSTMENTS.md)
- [环境检查记录](evidence/stage_delivery_20261127_verify.json)：91 项测试、88 个归档证据文件哈希通过
- [交付报告原文](reports/final_delivery.md)、[演示步骤](reports/demo_order.md)
- [验收结论](review/acceptance.md)、[独立核对结果](review/audit_results.json)
- [原交付包哈希](ORIGINAL_DELIVERY_HASHES.json)、[Git 归档文件哈希](SHA256SUMS.txt)

`evidence/tasks` 保留三案例各一份规范路径下的记录；`calls.json` 为完整调用账本数组。`evidence/fault_eval/tasks` 保留六任务记录。演示步骤原文中的路径指向实验室；离线审阅请使用本归档中的对应相对路径。

## 完整性与来源

原主包内部清单 100/100、故障子清单 39/39、两案例包清单 45/45 通过。两个交付包中的 33 份重叠任务文件一致，因此只归档一份。正文中的主 ZIP 大小、外部哈希和数量为旧值，准确接收信息见 ORIGINAL_DELIVERY_HASHES.json，不修改原文以掩盖差异。

归档文件统一 LF，路径经过脱敏，原 ZIP 哈希与 Git 文本哈希分别记录。清单用于验证文件完整性，不独立证明外部服务执行。input_manifest 的 NOT_RUN 是配置生成时快照，最终执行状态来自各任务记录。汇总中的 archived 行只作历史对照，不计入本轮通过。

## 结论边界

仅覆盖已审核固定设计点；Miller 基准 provisional、论文图 4-15 对应关系待确认；所有案例设计适用性仍为 needs_review，TC2 器件与 scale 既有限制保留。此阶段不等同于论文全部实验复现、自动参数优化或任意电路自动设计。

原始网表、模型、PSF、许可证、密钥、私有配置和完整 Spectre 日志留在实验室，不在本归档中。
