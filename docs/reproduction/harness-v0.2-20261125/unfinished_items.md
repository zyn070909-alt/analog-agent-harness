# 未完成项

## 1. Miller 论文对应关系

Miller 真实 STB 回归已五项 PASS，但：

- `baseline.miller.stb.json` 仍标记为 `provisional`；
- 论文图 4-15 与导出网表的对应关系仍待确认；
- M10 模型范围和 scale 重复定义警告需保留验收；
- 这不等同于论文全部数值的最终复现结论。

## 2. 叶柳审核

审核状态：**accept_with_conditions**。

- 审核提交：`faf0cd6`
- 审核版本：`05e598719ce0736f0ee0a30e84c928e4657c0ce9`
- 审核人：叶柳
- 审核时间：2026-11-25 15:01:54（北京时间）

条件：

- TC2_stage 当前规格可用于流程回归；`Ib/VDD/CL` 对应表4-22（E004），其余回归参数按 M001/M002 记录为人工补充；
- `v02-normal-real11` 的规格校验、参数一致性、尺寸映射、模型引用和 28 个实例连接检查通过；
- Miller 作为独立 STB 回归案例接受，使用核验原样网表，五项基准比较通过；
- 最终提交上的自动测试通过，入口拒绝缺基准配置，两个案例互换基准均无法通过比较；
- Miller baseline 仍为暂定，论文图4-15对应关系和设计适用性仍待确认；
- M8 饱和余量、M10 模型范围告警和 scale 影响保留。

审核记录：

```text
docs/reproduction/paper-to-repro-20261124/ye_liu_review.md
```

## 3. Git 与 PR

当前状态：

- 功能分支 `feat/harness-v0.2-20261125` 已推送；
- PR #6 已创建并 Merged：https://github.com/zyn070909-alt/analog-agent-harness/pull/6
- 叶柳提交 `29cbb88`、审核提交 `faf0cd6` 和文档提交 `952b602` 已整合；
- 最终回滚 bundle 已生成：`/home/DataTransfer/RFRL39_AgentHarness/harness-v0.2-final-20261125.bundle`；
- 目标分支 `codex/harness-v01` 已包含本次交付；
- 误生成文件仍未跟踪，但没有进入 PR。

团队任务：已完成。

剩余仅归档和保留条件：

- Miller baseline provisional；
- 论文图 4-15 对应关系待确认；
- M8/M10/scale 限制保留。

## 4. 交付边界

真实运行目录、受限网表、PSF、密钥和实验室配置不进入 Git。本文档引用的是 VM-only 路径和允许共享的摘要。

## 5. 返工修复待提交

- PR #6 已合并；本轮诊断证据校验、仿真预算和脱敏证据导出需要单独修复 PR。
- 返工后测试为 `paper_repro 33/33 + repro 18/18 + harness 9/9 = 60/60`。
- 修复 PR 的 base 为 `codex/harness-v01`。
