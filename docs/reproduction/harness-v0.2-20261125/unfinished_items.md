# 未完成项

## 1. Miller 论文对应关系

Miller 真实 STB 回归已五项 PASS，但：

- `baseline.miller.stb.json` 仍标记为 `provisional`；
- 论文图 4-15 与导出网表的对应关系仍待确认；
- M10 模型范围和 scale 重复定义警告需保留验收；
- 这不等同于论文全部数值的最终复现结论。

## 2. 叶柳审核

仍待确认：

- TC2 规格字段和来源；
- TC2 模板和参数映射；
- Miller 导出网表、builder、baseline 和 measurement 口径；
- 本次回归是否接受。

审核记录：

```text
docs/reproduction/paper-to-repro-20261124/ye_liu_review.md
```

## 3. Git 与 PR

未完成：

- 远端功能分支尚未推送；
- PR 尚未创建；
- 换行差异尚未最终清理；
- 回滚 bundle 尚未生成；
- 叶柳 worktree 的提交 29cbb88 需要整合进统一分支。

## 4. 交付边界

真实运行目录、受限网表、PSF、密钥和实验室配置不进入 Git。本文档引用的是 VM-only 路径和允许共享的摘要。
