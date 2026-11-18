# Harness Controller v0.1

`harness_controller.py` 把每轮状态转换成 `harness_input.json`，调用 LLM Adapter 得到 `llm_action.json`，再调用 `optimizer.py`。优化器通过 `circuit-interface/run_once.py` 评估候选；Harness 只读取 `metrics.json` 和 `run_manifest.json`，不解析 PSF。

## 运行前

在实验室机器准备 `circuit-interface/netlist/input.scs`、Spectre、Slurm 和 `psf` 命令。默认配置已预设 DeepSeek Flash，运行前在进程环境中设置 `DEEPSEEK_API_KEY`。需要更换服务时，可将 `llm_config.example.json` 复制为本地 `llm_config.json` 后修改。不要提交 `llm_config.json` 或密钥。

```bash
cd harness
python3 harness_controller.py --preflight
python3 harness_controller.py
```

手动检查单轮 action：

```bash
python3 harness_controller.py --action-file examples/stop_action.json
python3 harness_controller.py --action-file examples/optimize_action.json
```

手动运行也会更新状态；在独立实验目录执行，或先清理该实验的 `harness_state.json` 与 `harness_runs/`。`--dry-run --action-file ...` 仅验证 action，不运行电路。

## 配置与停止条件

`harness_config.json` 控制 `max_rounds`、`max_consecutive_failures`、参数边界、目标、约束和每轮优化候选数。`optimizer.py` 先评估 LLM 给出的候选，再在边界内随机采样其余候选；优先选择满足约束的结果，再按配置目标排序。每个候选都单独调用 `run_once.py`，默认每轮 2 次真实评估。

停止原因写在 `harness_state.json` 的 `stop_reason`：`llm_stop`、`max_rounds` 或 `consecutive_failures`。失败轮不更新 `current_metrics`。继续运行同一实验时保留状态与历史目录；新实验需使用新的 `--state` 和 `--runs-dir` 路径。

## 追溯

`harness_runs/round_0001/` 等目录保存输入、action、适配器日志、优化器日志、逐候选参数、`run_once` 返回码、manifest、metrics、轮次状态。`round.json` 记录工具命令和返回码。第 2 轮的 `harness_input.json` 应与第 1 轮 `round.json` 的 `metrics` 一致。

真实 Spectre 验收必须在实验室运行并核对 `run_manifest.json` 中 `simulation.status`、`result_freshness.status`、`parameter_consistency.status` 均为 `success`；离线模拟测试不构成真实仿真通过。
