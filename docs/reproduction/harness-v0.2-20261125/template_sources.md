# 模板与来源表

| 项目 | TC2_stage | Miller 4.3.2 | 来源 |
|---|---|---|---|
| 主论文节 | 4.3.3 | 4.3.2 | 主论文 DOCX |
| 证据包 | `tc2_stage.evidence.json` | `miller_4_3_2/evidence.json` | 论文证据与人工审计 |
| 独立规格 | `tc2_stage.base_spec.json` | `miller_4_3_2/base_spec.json` | 论文/导出网表 |
| 测量定义 | `tc2_stage/measurement.json` | `miller_4_3_2/measurement.json` | AC/noise 或 STB |
| 正式 builder | `build_tc2_template.py` | `miller_4_3_2/build_miller_template.py` | 叶柳实现 |
| 模板根 | 实验室 TC2 template | `/home/DataTransfer/RFRL39_YeLiu` | 实验室 VM |
| baseline | TC2 direct run | `baseline.miller.stb.json` | 叶柳首轮成功运行 |
| 真实运行 | `v02-normal-real11`、`v02-cc-error-real1` | `miller-20261125-134104` | VM-only evidence |
| 已知限制 | M8/M10/scale | baseline provisional、图4-15待核验、M10告警 | 保留 |

## 来源规则

- 论文直接值必须绑定 evidence_id。
- 人工补充值不得写成论文直接值。
- 缺失项必须写 `missing` 和来源说明。
- Miller 使用自己的导出网表、builder 和 baseline，不复制 TC2 参数。
- 受限原始文件留在实验室，Git 只提交摘要和接口材料。
