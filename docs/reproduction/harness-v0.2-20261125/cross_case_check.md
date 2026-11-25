# 跨案例检查

## 结论

TC2_stage、Cc 错误案例和 Miller 4.3.2 已通过同一 Harness 入口完成真实运行；Miller 使用自己的 builder、baseline 和模板路径，没有复用 TC2 的 4 pF 负载、拓扑或 baseline。

## 案例区分

| 项目 | TC2_stage | Cc 错误案例 | Miller 4.3.2 |
|---|---|---|---|
| `case_id` | `tc2_stage` | `tc2_stage_cc_error` | `miller_4_3_2` |
| 配置 | `case.vm.example.json` | `case_cc_error.vm.example.json` | `miller_4_3_2/case.json` |
| builder | `build_tc2_template.py` | `build_tc2_template.py` | `build_miller_template.py` |
| baseline | TC2 direct run | TC2 direct run | `baseline.miller.stb.json` |
| 真实运行 | `v02-normal-real11` | `v02-cc-error-real1` | `miller-20261125-134104` |
| 结果 | 五项 PASS | 五项 PASS | 五项 PASS |

## Miller 独立性

Miller 任务记录中的 builder 和 baseline 路径均指向：

```text
/home/DataTransfer/RFRL39_YeLiu/harness-miller-v02/tools/paper_repro/examples/cases/miller_4_3_2/
```

不是 TC2 的 builder 或 baseline。Miller 的 measurement 使用 `spectre_stb_loop_gain`，不同于 TC2 的 AC/noise 对比口径。

## 错误案例配置检查

单元测试覆盖：

- `real_llm_required` 禁止 fixture；
- 诊断只能修改案例配置允许的字段；
- 无值、无证据或值不一致的修复建议会被拒绝；
- 错误配置不会静默进入仿真。

## 验收状态

- TC2 正常真实运行：PASS
- Cc 错误恢复真实运行：PASS
- Miller 真实 STB 回归：PASS
- 不同 case_id 加载不同 builder/baseline：PASS
- Miller baseline provisional 和论文图 4-15 对应关系：未验证项，保留

## 审核状态

叶柳已在 `faf0cd6` 记录 `accept_with_conditions`。条件包括 Miller baseline provisional、论文图4-15对应关系待确认，以及 M8/M10/scale 限制保留；这不影响流程回归验收。
