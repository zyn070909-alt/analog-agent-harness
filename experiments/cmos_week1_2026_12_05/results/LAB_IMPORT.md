# 实验室原始材料导入核对

来源：用户上传的 github_lab_results.zip，169个成员，562843字节。全部解包文件原样保存在 lab/，原始ZIP保存在 ../archives/。校验清单见lab_file_manifest.json。

- 基准GDS和CDL的SHA-256与运行记录一致。
- LVS报告包含CORRECT；DRC仍为52条。
- PEX三阶段返回0，提取43个电阻、77个电容。
- 前仿3064行、后仿3067行CSV时间严格递增；用已归档metrics函数重算6项指标，与原metrics.json一致。这是数据一致性核对，不是重跑EDA或独立算法认证。
- Spectre前后仿均0 errors、14 warnings；模型相关警告未关闭。
- oa-git基准/修改快照、VCO演示文件、两次失败自主会话代码与结果均保留。
- emddr0d_第13步实际错误：bash: python: command not found。ktumwy70最终采集为45步。两次会话状态都是budget_reached，没有合格候选。
- finish/status.json的finished_at早于后续仿真事件，原文件保持原样；不要只凭该字段推断最终完成时间。

此包由采集器排除了PDK/模型源文件、PSF/SVDB二进制、完整模型会话等内容；因此不是完整EDA环境备份。原始analog_project_results.zip不是本次收到的文件，不冒称已收到该ZIP，但本次包已包含核心报告、波形和设计证据。
