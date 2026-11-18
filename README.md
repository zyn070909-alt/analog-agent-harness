# analog-agent-harness

模拟电路自动设计 Agent Harness。`circuit-interface/` 提供 `parameters.json → run_once.py → metrics.json + run_manifest.json`；`harness/` 提供 LLM 决策、Controller 状态循环和有界优化器。

从 [`harness/README_controller.md`](harness/README_controller.md) 开始配置和运行。离线接口测试：`python3 -m unittest discover -s harness/tests -v`。真实 Spectre 闭环需要实验室网表、仿真工具和 LLM API 配置。
