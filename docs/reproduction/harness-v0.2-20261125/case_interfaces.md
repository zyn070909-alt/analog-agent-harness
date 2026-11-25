# 案例接口清单

## 1. 通用字段

| 字段 | TC2_stage | Cc 错误案例 | Miller 4.3.2 |
|---|---|---|---|
| `case_id` | `tc2_stage` | `tc2_stage_cc_error` | `miller_4_3_2` |
| `evidence_package` | 已有 | 已有 | `evidence.json` |
| `base_spec` | 已有 | 已有 | `base_spec.json` |
| `measurement_definition` | 已有 | 已有 | `measurement.json` |
| `lab_config` | VM restricted | VM restricted | `lab_config.miller.json` |
| `baseline` | TC2 baseline | TC2 baseline | `baseline.miller.stb.json` |
| `template_builder` | `build_tc2_template.py` | `build_tc2_template.py` | `build_miller_template.py` |
| `template_root` | 实验室 TC2 模板 | 实验室 TC2 模板 | `/home/DataTransfer/RFRL39_YeLiu` |
| `budgets` | 已配置 | 已配置 | `max_total_simulations=1` |
| `diagnosis` | 未启用 | Cc 受限修复 | 未启用 |

## 2. TC2_stage

```text
tools/paper_repro/examples/cases/tc2_stage/case.vm.example.json
tools/paper_repro/examples/cases/tc2_stage/case_cc_error.vm.example.json
tools/paper_repro/build_tc2_template.py
```

真实运行：

```text
v02-normal-real11
v02-cc-error-real1
```

## 3. Miller 4.3.2

```text
tools/paper_repro/examples/cases/miller_4_3_2/
  case.json
  evidence.json
  base_spec.json
  measurement.json
  baseline.miller.stb.json
  lab_config.miller.json
  build_miller_template.py
  run_once.py
  extract_miller_stb.py
```

真实运行：

```text
/home/DataTransfer/RFRL39_YeLiu/miller-harness-runs/miller-20261125-134104
```

Miller 使用叶柳分支 `feat/ye-liu-miller-v02-20261125` 的 `29cbb88`，基于 `cec7eee`。

## 4. 叶柳仍需确认

- Miller 导出网表与论文图 4-15 的对应关系；
- baseline provisional 是否可作为回归基准；
- M10 模型范围和 scale 重复定义警告的接受方式；
- TC2/Miller 规格与模板审核结论。
