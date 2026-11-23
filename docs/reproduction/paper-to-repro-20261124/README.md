# 论文证据包到复现流程交付

- 日期：2026-11-24
- 基线：`codex/harness-v01` 快照，远端提交 `3becf96`
- 本地分支：`feat/paper-to-repro-20261124`
- 状态：VM 真实 Spectre 联调通过；正式人工确认、叶柳正式构建器和远端 PR 未完成
- 设计适用性：`needs_review`

## 交付内容

- `tools/paper_repro/`：证据包抽取、规则校验、人工确认、模板调用、运行编排和报告。
- `tools/paper_repro/vm/`：虚拟机路径配置、环境检查和启动脚本。
- `tools/repro/repro_cli.py`：新增回归模式和内嵌曲线处理，不改变默认严格行为。
- `docs/reproduction/paper-to-repro-20261124/field_sources.md`：字段来源表。
- `docs/reproduction/paper-to-repro-20261124/template_interface.md`：模板构建接口说明。
- `docs/reproduction/paper-to-repro-20261124/local_integration_report.md`：本地真实 LLM + 脱敏构建/运行报告。
- `docs/reproduction/paper-to-repro-20261124/build_consistency.json`：构建清单和文件哈希摘要。
- `docs/reproduction/paper-to-repro-20261124/real_llm_extraction.json`：真实 LLM 抽取结果脱敏副本。
- `docs/reproduction/paper-to-repro-20261124/real_integration_report.md`：VM 真实 Spectre 联调报告。
- `docs/reproduction/paper-to-repro-20261124/real_integration_summary.json`：真实联调指标、比较和证据哈希。
- `docs/reproduction/paper-to-repro-20261124/verification_summary.json`：本地和 VM 验证结果汇总。

## 一条启动命令

```bash
python tools/paper_repro/paper_repro.py extract \
  --evidence tools/paper_repro/examples/tc2_stage.evidence.json \
  --spec-template tools/paper_repro/examples/tc2_stage.base_spec.json \
  --runs-dir tools/paper_repro/runs \
  --llm-provider codex
```

初始结果为 `needs_review`，这是要求人工确认后的正常停止点。

## 人工确认后的继续运行命令

```bash
python tools/paper_repro/paper_repro.py continue \
  --task-dir tools/paper_repro/runs/<task-id> \
  --confirmation tools/paper_repro/runs/<task-id>/review/confirmation.json \
  --builder tools/paper_repro/examples/mock_template_builder.py \
  --lab-config tools/paper_repro/examples/lab_config.example.json \
  --baseline tools/repro/examples/metrics_baseline.json
```

正式联调时：

- `--builder` 替换为叶柳交付的 TC2_stage 模板构建器。
- `--lab-config` 替换为实验室本地模型配置。
- 将 `mock_template_builder.py` 和 `mock_run_once.py` 的执行结果标记为脱敏模拟，不得作为真实 Spectre 证据。

## 测试

```text
tools/paper_repro: 12/12 PASS
tools/repro:       17/17 PASS
harness:           9/9 PASS
```

## 当前阻塞

1. 叶柳的正式模板构建器尚未交付，接口按 `template_interface.md` 约定。
2. 实验室模型、真实网表、Spectre、Slurm 和许可证未在当前环境提供。
3. 当前人工确认使用 `LOCAL-TEST-ONLY` 替身，不是真实人工批准。
4. 因此本次最强结论为：流程集成通过，真实联调和设计适用性仍为 `needs_review`。