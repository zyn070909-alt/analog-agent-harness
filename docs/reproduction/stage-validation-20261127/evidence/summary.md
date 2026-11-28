# 实验运行汇总

该表核对提交记录，不替代独立执行。ARCHIVED 为历史归档，不计入本轮通过。

| 案例 | 范围 | 结论 | AI提取记录 | LLM/仿真调用 | 失败调用 | 指标通过 |
|---|---|---|---|---|---|---|
| tc2_stage | new_run | PASS | True | 1/1 | 0 | 5/5 |
| miller_4_3_2 | new_run | PASS | True | 1/1 | 0 | 5/5 |
| diode_load_cs_4_3_1 | new_run | PASS | True | 1/1 | 0 | 1/1 |
| tc2_stage | archived | ARCHIVED_PASS | True | 1/1 | 0 | 5/5 |
| miller_4_3_2 | archived | ARCHIVED_UNVERIFIED | False | 0/0 | 0 | 5/5 |
| diode_load_cs_4_3_1 | archived | ARCHIVED_UNVERIFIED | False | 0/0 | 0 | 1/1 |

本轮三个案例回归全部通过：True。

## 需处理项

miller_4_3_2: invalid:call_ledger, missing:successful_spectre_call
diode_load_cs_4_3_1: missing:task_record.json, missing:call_ledger
