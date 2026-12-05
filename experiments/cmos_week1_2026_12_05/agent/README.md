# 第二项：自主 Agent/Harness + 内置 Virtuoso 调度

本版将 Virtuoso 执行及 DRC/LVS 验证纳入代理的专用工具。接收自然语言目标，由 DeepSeek 选择工具，读取结果后继续工作。

## 启动

Mac 下载并解压压缩包后，在终端运行：

```bash
bash ~/Downloads/deepseek_eda_agent/START_STEP2.command
```

脚本备份实验室已安装的 agent.py，上传本版，然后新建自主改图验收会话。旧会话及原版图保留。输入SSH密码和隐藏的中转API Key；中转无需Key时回车。

默认地址与模型为用户提供的 `http://10.161.120.48:3458/v1`、`deepseek-v4.1-flash-1017`。Key不保存，也不传给工具子进程。只有实验室能够验证本次真实API和EDA运行，云端测试未使用该内网连接。

## 验收任务

在独立候选单元中将一段M1路径加宽0.02μm，器件参数、连接及端口不变。生成GDS/CDL，使用内置工具跑DRC/LVS，报告几何变化、DRC前后情况及LVS结果。详见GOAL.txt。

该任务用于验收自主改图与工具调度，不是性能优化实验，不处理尚待老师确认的芯片级BORDER/密度填充问题。DRC不要求清零，但LVS须通过，改图前后几何须有证据。仅改单元名或复制原GDS不算改图。

## 架构

| 部分 | 实现 |
|---|---|
| 模型决策 | OpenAI兼容Chat Completions，JSON动作协议 |
| 文件与代码操作 | read_file、write_file、shell |
| Virtuoso调度 | virtuoso：SKILL路径→errset包装→非交互执行→超时处理→加载标记与日志 |
| 物理验证 | verify：drc/lvs→独立运行目录→结构化报告、输入哈希 |
| 会话与恢复 | state.json、工具结果、pending检查、同会话文件锁 |
| 上下文 | 超过阈值自动归档历史，保留任务、最近对话和工具台账，不再直接因上下文长度退出 |
| 输出截断 | 要求模型拆分短动作，连续3次截断才停止 |
| 完成判断 | 同一GDS与top的DRC已执行、LVS通过、Virtuoso加载成功；缺证据不能标记完成 |

这是项目级自主代理实现，不是完整复刻Codex产品。没有实现GUI视觉操作、跨项目泛化、硬隔离沙箱、多代理、成熟任务队列或长期服务。shell是用户普通账号下的代码执行，模型策略限制不是操作系统权限隔离。

工具读到的项目片段与日志会发送给指定模型中转，请在具有相应授权的环境使用。不要把Key、PDK和带工艺内容的会话文件公开发布。

## 判定与证据

控制台会打印`script_loaded`、DRC计数及LVS结论。每个会话保存：

- `state.json`：任务、对话、步骤与工具台账。
- `result_*.json`和`tool_*.log`：实际工具结果。
- `context_archive_*.json`：完整旧上下文归档。
- `check_*/`：独立DRC/LVS原始报告与输入哈希。
- `qualification.json`：框架验证证据是否齐全。
- `REPORT.md`：实际完成、几何改动与限制。

`model_finished`只表示代理结束。`workflow_evidence_complete`只表示规定的工具链证据齐全，不独立证明几何修改正确，也不表示DRC clean。需要核对报告里的改前/改后宽度与坐标。

## 预算与恢复

默认最多30次模型决策、约25分钟调度预算，单次请求/工具可能使实际耗时超过这个预算。达到预算表示暂停，不表示完成。

实验室Linux继续已有会话：

```bash
cd /home/project/SMIC110MMRF/ZYN
/home/RFRL39/.venvs/oa-git/bin/python deepseek_eda_agent/agent.py --resume /本次打印的会话目录 --steps 20 --minutes 20
```

没有API Key写盘；恢复时需要重新输入或由本机环境提供。进程被中断后不保证EDA事务回滚，代理须检查现场。

## 本地验证

16项自动化测试已通过，覆盖请求协议、动作解析、文件边界、密钥不传工具、命令失败/超时、截断重试、恢复、上下文归档、Virtuoso错误退出识别、DRC/LVS包装调度、同GDS判据与提前完成拒绝。

```bash
cd deepseek_eda_agent
python3 -m unittest -v test_agent.py
```

测试使用模拟模型/EDA可执行程序，验证控制逻辑，不充当真实工艺实验。真实自主改图能否通过，以实验室本次运行结果为准。
