# Harness v0.2 返工修复 PR 说明

- 目标分支：`codex/harness-v01`
- 建议分支：`fix/harness-v02-evidence-budget-20261125`
- 上游已完成：PR #6 已合并
- 返工范围：诊断证据校验、仿真预算和脱敏证据导出

## 修复内容

1. `apply_diagnosis_action` 不只检查 evidence_ids 非空，还会验证：
   - evidence_id 存在于本任务证据包；
   - evidence 的 `field_hint` 支持被修复字段；
   - 缺少或伪造 evidence_id 时拒绝执行。
2. 仿真调用前检查 `max_total_simulations`：
   - 达到预算时不调用 runner；
   - `stop_reason=simulation_budget_exhausted`；
   - 成功或失败的实际 runner 调用都计数；
   - 继续任务沿用累计计数。
3. 新增 `export_sanitized_evidence.py`：
   - 从正常 TC2、Cc 错误和 Miller 真实任务导出脱敏证据；
   - 不包含网表、PSF、工艺文件、密钥和完整日志；
   - 提供 SHA-256 清单。

## 验证

```text
paper_repro: 33/33 PASS
repro:       18/18 PASS
harness:      9/9 PASS
合计:        60/60 PASS
```

## 脱敏证据导出

```bash
python3 tools/paper_repro/export_sanitized_evidence.py \
  --normal-task /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/v02-normal-real11 \
  --cc-task /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/v02-cc-error-real1 \
  --miller-task /home/DataTransfer/RFRL39_YeLiu/miller-harness-runs/miller-20261125-134104 \
  --output /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/sanitized-evidence-20261125
```

## 保留限制

- Miller baseline provisional；
- 论文图 4-15 对应关系待确认；
- M8/M10/scale 限制保留。
