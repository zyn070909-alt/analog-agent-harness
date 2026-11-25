# Harness v0.2 可集成版本 PR 描述草稿

## 标题

feat: deliver case-driven Harness v0.2

## 基线

- 目标分支：`codex/harness-v01`
- 基线包含 `a5d7731`
- 功能分支：`feat/harness-v0.2-20261125`
- Miller 作者分支：`feat/ye-liu-miller-v02-20261125` / `29cbb88`
- 叶柳审核：`accept_with_conditions` / `faf0cd6`
- PR：https://github.com/zyn070909-alt/analog-agent-harness/pull/6
- 最终 HEAD：`952b60287832fcb487b1fd23bde78f22bcbf6e06`

## 变更

- 统一 `start / continue / status` 入口；
- 固定任务阶段和 `task_record.json`；
- 案例配置驱动 builder、measurement、baseline 和 budgets；
- 真实 LLM schema 契约、安全 key 文件、CA bundle；
- 状态别名 `accepted/confirmed/ok -> extracted`；
- Cc 单位错误真实诊断、受限修复、checkpoint 和预算；
- SI 参数写入与回读校验；
- Miller 4.3.2 专用 STB builder、baseline、measurement 和真实回归；
- 回归测试覆盖正常流程、错误流程、授权字段、状态别名、SI 单位和案例独立性。

## 验证

```text
paper_repro: 27/27 PASS
repro:       18/18 PASS
harness:      9/9 PASS
```

## 真实演示

- `v02-normal-real11`：completed，五项 PASS；
- `v02-cc-error-real1`：completed，诊断 1 次、修复 1 次、五项 PASS；
- `miller-20261125-134104`：completed，真实 STB，五项 PASS；
- TC2 与 Miller 使用不同 builder、baseline 和测量口径。

## 不包含

- 不包含 `paper_repro_runs/`；
- 不包含 `restricted/`；
- 不包含真实网表、PSF、密钥和完整 Spectre 日志；
- 不合并目标分支；
- 不宣称 Miller 的论文图 4-15 数值关系已经最终确认。

## 提交前门禁

- [x] 整合叶柳 `29cbb88`
- [x] 整合后测试 27/18/9
- [x] 换行差异已检查；误生成文件未进入 PR，仍待本地清理
- [x] 生成回滚 bundle
- [x] 叶柳审核记录（accept_with_conditions）
- [x] 用户明确授权后推送并创建 PR
