# TC2_stage 回归联调复现

在实验室环境中使用 paper-repro 联调代码（本次使用 `02edb48`）及本分支的
`tools/paper_repro/build_tc2_template.py`。

在 Slurm 计算节点可访问的共享目录中创建新任务。先按联调代码的 README
执行抽取，再用本次候选规格生成并填写确认文件。回放时可使用 fixture。
运行前确认新任务的 `build/task` 尚未创建。

从联调代码仓库运行。以下变量均使用实验室环境中的绝对路径。

```bash
python3 -u tools/paper_repro/paper_repro.py continue \
  --task-dir "${TC2_TASK:?}" \
  --confirmation "$TC2_TASK/review/confirmation.json" \
  --builder "${TC2_BUILDER:?}" \
  --lab-config "${TC2_LAB_CONFIG:?}" \
  --baseline "${TC2_BASELINE:?}"

```

检查命令退出码、最终状态和 `report/final_report.md` 中的五项基准比较。
原始网表、模型、实验室配置及完整运行日志留在实验室。
