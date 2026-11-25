# Miller 4.3.2 真实 STB 回归演示记录

- 日期：2026-11-25
- 任务：`miller-20261125-134104`
- 任务目录：`/home/DataTransfer/RFRL39_YeLiu/miller-harness-runs/miller-20261125-134104`
- 叶柳分支：`feat/ye-liu-miller-v02-20261125`
- 叶柳提交：`29cbb88`
- 状态：`completed`
- 工作模式：regression
- LLM：真实 openai-compatible API，非 fixture
- 构建器：`tools/paper_repro/examples/cases/miller_4_3_2/build_miller_template.py`
- 仿真：真实 Spectre STB loop-gain
- 对比：五项全部 PASS

## 任务结果

```text
case_id: miller_4_3_2
status: completed
current_stage: report
stop_reason: completed
llm_extraction: success
template_build: success
simulation: success
comparison: success
budget_usage.simulations: 1
```

模型记录：

```text
model: SMIC110 p33_mis_ckt/n33_mis_ckt
corner: tt + mos_tt
```

## 五项指标

| 指标 | 结果 |
|---|---:|
| Loop gain @1Hz | 93.185291494 dB |
| Loop BW | 349.735429061 Hz |
| Loop UGF | 8,984,190 Hz |
| PM | 60.9048 deg |
| Input noise @10Hz | 7.33869e-8 V/sqrt(Hz) |

比较结果：

```text
comparison.status: PASS
overall_pass: true
```

五项均为 PASS，包括增益、带宽、UGF、相位裕度和噪声。

## VM-only evidence

```text
task_record.json
run/run_result.json
output/comparison.json
build/task/build_manifest.json
report/final_report.md
```

原始网表、PSF 和完整运行目录留在实验室，不进入 Git。

## 保留限制

- `baseline.miller.stb.json` 状态为 `provisional`；
- 论文图 4-15 的波形与本次导出网表的对应关系仍需确认；
- 叶柳 README 记录 M10 模型范围和 scale 重复定义警告，需随验收保留；
- 本次结果证明 Miller 专用案例可真实运行，不等同于论文数值的最终复现结论。
