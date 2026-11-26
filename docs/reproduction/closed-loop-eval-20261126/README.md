# Closed-loop Repair vs Single Execution

- 日期：2026-11-26
- 负责人：冯嘉轩
- 案例：TC2_stage
- 结论范围：案例级，不宣称统计显著性
- 目标：比较无修正模式与闭环修正模式的完成情况、指标、调用成本和停止原因

## 实验矩阵

| 场景 | 无修正模式 | 闭环模式 |
|---|---|---|
| 正常配置 | 正常完成并仿真 | 正常完成并仿真 |
| Cc 单位错误 | 仿真前识别并停止 | 恢复冻结规格中的 Cc 后继续 |
| 模型引用路径错误 | 仿真前识别并停止 | 从实验室允许路径中恢复后继续 |

六个任务分别建立新目录，使用相同证据包、确认规格输入、模型库、baseline、builder 和预算。

## 实现范围

本实验不新建流程框架，只复用现有 `start / continue / status`：

- `v02.py` 增加 `fail_closed` 模式；
- 增加模型引用路径故障注入、允许列表校验和恢复；
- 增加 `calls.jsonl` 调用账本，失败调用同样计入预算；
- `closed_loop_eval.py` 只负责生成六个案例配置、顺序运行和生成结果表；
- 停止任务不执行 Spectre，不使用 fixture 冒充真实运行。

模型路径由实验室 `lab_config.json` 的 `allowed_model_paths` 提供。若未显式配置，则从实验室模板网表中读取唯一一个与 `model_library + corner_section` 对应的路径，并验证：

- 路径与允许列表完全一致；
- 路径真实存在；
- 路径位于 `model_root` 下；
- 模板中该 corner 只存在一个唯一路径。

## 预算

每个任务使用相同预算：

```text
max_diagnosis_rounds = 1
max_repair_attempts = 1
max_total_simulations = 1
max_llm_calls = 3
```

失败的 LLM 或 Spectre 调用也会写入调用账本并计入预算。

## 运行命令

在虚拟机仓库根目录执行：

```bash
python3 tools/paper_repro/closed_loop_eval.py prepare \
  --runs-dir /home/DataTransfer/RFRL39_AgentHarness/closed_loop_eval_20261126 \
  --lab-config /home/DataTransfer/RFRL39_AgentHarness/restricted/lab_config.json \
  --baseline /home/DataTransfer/RFRL39_AgentHarness/evidence_1123/real_curve_bundle/direct_run_1_metrics.json \
  --llm-config /home/DataTransfer/RFRL39_AgentHarness/restricted/llm_config.json
```

```bash
python3 tools/paper_repro/closed_loop_eval.py run \
  --runs-dir /home/DataTransfer/RFRL39_AgentHarness/closed_loop_eval_20261126
```

```bash
python3 tools/paper_repro/closed_loop_eval.py report \
  --runs-dir /home/DataTransfer/RFRL39_AgentHarness/closed_loop_eval_20261126 \
  --export-dir /home/DataTransfer/RFRL39_AgentHarness/closed_loop_eval_20261126_sanitized
```

## 预期调用

若全部成功：

```text
任务运行数：6
真实 LLM 提取：6
真实 LLM 诊断修复：2
真实 Spectre：4
无修正故障任务仿真：0
人工干预：0
setup confirmation：每任务 1 次
```

## 结果表字段

`RESULTS.md` 固定输出：

```text
场景
模式
是否完成
最终指标误差
LLM调用数
仿真调用数
人工干预数
耗时
停止原因
```

## 实际结果

正式实验使用虚拟机中的真实 LLM 和真实 Spectre，共运行六个独立任务。完整结果见 `RESULTS.md`，脱敏任务证据见 `evidence/`。

结果摘要：

- 正常配置：无修正和闭环均完成，五项指标 5/5 PASS；
- Cc 单位错误：无修正模式仿真前停止；闭环模式恢复确认值 `1.2 pF`，回读为 `1.2e-12 F`，完成并 5/5 PASS；
- 模型引用路径错误：无修正模式仿真前停止；闭环模式从实验室模板允许路径恢复，校验 PASS，完成并 5/5 PASS；
- 六次任务共 8 次真实 LLM 调用、4 次真实 Spectre 调用，无 fixture；
- 所有调用均记录 return_code，全部成功；
- 实验运行期间人工干预为 0，每个任务各有 1 次实验设置确认；
- 全部自动校验项 `all_checks_pass=true`。

本结果只支持 TC2_stage 的案例级结论，不宣称统计显著性。

测试结果：

```text
paper_repro: 45/45 PASS
repro:       18/18 PASS
harness:      9/9 PASS
```

## 验收清单

- [x] 六个任务目录均存在且相互独立；
- [x] 正常配置两种模式均完成且五项指标 PASS；
- [x] Cc 无修正任务在仿真前停止；
- [x] Cc 闭环任务完成且五项指标 PASS；
- [x] 模型路径无修正任务在仿真前停止；
- [x] 模型路径闭环任务完成且五项指标 PASS；
- [x] 模型修复只使用实验室允许路径；
- [x] 每次 LLM 和 Spectre 实际调用均有返回码；
- [x] 失败调用计入预算；
- [x] 无 fixture 进入六次主实验证据；
- [x] 脱敏证据中不包含网表、PSF、模型文件、密钥或完整 Spectre 日志；
- [x] 结果结论仅限定于 TC2_stage 案例。
