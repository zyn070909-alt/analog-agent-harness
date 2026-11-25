# Harness v0.2 返工测试结果

- 日期：2026-11-25
- 返工内容：诊断证据校验、仿真预算、脱敏证据导出
- 目标分支：`codex/harness-v01`

## 测试命令

```bash
export PYTHONUTF8=1
export PYTHONIOENCODING=utf-8

python3 -m unittest discover -s tools/paper_repro/tests -q
python3 -m unittest discover -s tools/repro/tests -q
python3 -m unittest discover -s harness/tests -q
```

## 本地结果

```text
paper_repro: 33/33 PASS
repro:       18/18 PASS
harness:      9/9 PASS
合计:        60/60 PASS
```

## 新增回归覆盖

- 伪造 evidence_id 被拒绝；
- evidence_id 不存在时被拒绝；
- evidence 不支持被修复字段时被拒绝；
- evidence_ids 为空时被拒绝；
- 仿真预算耗尽时不调用 runner；
- runner 失败调用计入 simulations；
- 脱敏导出不复制网表，私有路径被替换。
