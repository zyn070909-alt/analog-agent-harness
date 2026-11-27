# 闭环修正与单次执行对照实验结果

样本范围：仅 TC2_stage，案例级结论，不宣称统计显著性。

| 场景 | 模式 | 是否完成 | 最终指标误差 | LLM调用数 | 仿真调用数 | 人工干预数 | 耗时(s) | 停止原因 |
|---|---|---:|---|---:|---:|---:|---:|---|
| 正常配置 | 无修正 | 是 | PASS 指标 5/5; max_rel=0.2238% | 1 (1成功/0失败) | 1 | 0 (setup=1) | 30.0 | completed |
| 正常配置 | 闭环 | 是 | PASS 指标 5/5; max_rel=0.2238% | 1 (1成功/0失败) | 1 | 0 (setup=1) | 21.0 | completed |
| Cc 单位错误 | 无修正 | 否 | N/A (未进入仿真) | 1 (1成功/0失败) | 0 | 0 (setup=1) | 19.0 | pre_simulation_validation_failed:parameter_value |
| Cc 单位错误 | 闭环 | 是 | PASS 指标 5/5; max_rel=0.2238% | 2 (2成功/0失败) | 1 | 0 (setup=1) | 17.0 | completed |
| 模型引用路径错误 | 无修正 | 否 | N/A (未进入仿真) | 1 (1成功/0失败) | 0 | 0 (setup=1) | 15.0 | pre_simulation_validation_failed:model_reference_path |
| 模型引用路径错误 | 闭环 | 是 | PASS 指标 5/5; max_rel=0.2238% | 2 (2成功/0失败) | 1 | 0 (setup=1) | 200.0 | completed |

## 校验清单

- [x] `six_tasks_present`
- [x] `same_input_hashes`
- [x] `all_real_llm`
- [x] `normal_pair_completed`
- [x] `faulty_fail_closed_stopped`
- [x] `faulty_repair_completed`
- [x] `all_call_return_codes_present`
- [x] `no_human_intervention`
