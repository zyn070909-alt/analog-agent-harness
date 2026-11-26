# Harness 阶段交付与实验室运行准备

2026 年 11 月 26 日晚，PR #8 与 PR #9 已整合。统一基线同时包含三种电路的运行接口、有限故障修复、调用账本和对照实验。目标是在 11 月 28 日中午前交付统一版本、三案例运行记录、真实 AI 连续演示和阶段报告。

今晚本机完成的是代码整合与离线验证；未新增真实 LLM 或 Spectre 运行。明天的结果必须来自新任务目录，不能把归档结果填写成本轮结果。

- [实验室操作步骤](LAB_RUNBOOK.md)
- [演示步骤和验收表](DEMO.md)
- [阶段报告](STAGE_REPORT.md)
- 准备工具：`tools/stage_delivery/prepare_lab.py`
- 本机检查：`tools/stage_delivery/verify_local.py`

## 本机验证

在仓库根目录执行，报告路径放在仓库外：

```bash
python3 tools/stage_delivery/verify_local.py --output /absolute/private/path/local-verification.json
```

当前通过 paper_repro 45 项、repro 19 项、harness 9 项、本机工具与异常边界 18 项，共 91 项。四组历史证据清单合计 88 个文件哈希通过。哈希校验说明文件完整性，不等同于独立重跑实验室仿真。

macOS 连续两轮测试已统一解析临时目录路径，默认环境下也能通过，不再需要另设 TMPDIR。

## 版本使用

以本次交付记录中的完整提交号为准。`codex/harness-v01` 与 `harness-v0.2` 对齐到同一交付提交；版本功能沿用 v0.2，含对照实验扩展，暂不据此宣称完整 v0.3 已验收。历史文档是当时的运行记录，明天的命令以本目录为准。

## 本机追加材料

见 [本机配置与结果汇总](LOCAL_WORK.md)。新增隐藏密钥配置入口、共源级真实 AI 提取入口、异常输入验证、结果自动汇总和离线阶段说明页。当前真实 AI 调用因缺少私有配置仍未执行。
