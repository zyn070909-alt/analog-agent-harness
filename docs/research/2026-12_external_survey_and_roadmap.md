# Analog-Agent-Harness 外部调研与实施建议

2026-12-19 ｜ 依据公开仓库、评测协议和论文摘要。未运行商业 PDK，以下接口均为建议。

建议先建立独立评分器，再接入尺寸优化和版图工具。首批用自编五管 OTA、两级运放各跑 SMIC110 和 SMIC55，形成四个可重复执行的测试。读图推理另行计分。

## 1. Razavi-Bench 的结构与评分

[官网](https://razavi-bench.tokenzhang.com/)和[任务清单](https://github.com/Arcadia-1/razavi-bench/blob/main/data/tasks.jsonl)共列出 50 题。第一部分 30 题覆盖 MOS 小信号、共源、共栅、源跟随器、反相器、共源共栅、反馈和跨阻放大器。第二部分 20 题涉及振荡器、相噪、再生与锁存、分频、射频输入匹配和 LDO 噪声。清单未列出独立的 5T OTA 或完整运放定尺寸任务。官网另链的 [Analog Design Bench](https://analog-design-bench.tokenzhang.com/) 评测长时设计任务，两套榜单不可混用。

[运行协议](https://github.com/Arcadia-1/razavi-bench/tree/main/tools)以 data/tasks.jsonl 为入口。用 task_slug 关联结果，只发送 prompt 和顺序排列的 figures，46 题带一张 PNG，4 题纯文本。每题独立答三次，共 150 份回答。单条用户消息，无系统提示、工具、联网或反馈。官方 direct_qa_openrouter.py 负责请求。评分端单独读取 golden_solution 和 rubric，由 GPT-6 Luna 最高推理档按 0–4 分判定拓扑、器件作用、主导机制、趋势和假设。榜单同时报告分数范围、用量和费用，资源统计只含答题端。

本地适配器可实现 read_task(slug) → {prompt, figures} 和 grade(slug, answer) → {score, reason}。禁止答题进程读取答案目录。改变裁判或允许调用仿真时另记协议版本。[许可](https://github.com/Arcadia-1/razavi-bench/blob/main/LICENSE)区分 Apache-2.0 代码和受限材料。仅在许可范围内本地研究评测，未经书面许可不得将题图、答案、评分材料或输出并入新基准、分发或用于训练。市场只发布适配器。

### 自编 SMIC 测试的结构与测量

五管 OTA 采用 NMOS 差分对、1∶1 PMOS 镜像负载和尾电流源。固定偏置接口、输入共模和负载，明确外部偏置功耗是否计入。匹配、尾源交流阻抗足够大时，差分输入使两支路电流变化为 ±gm·vid/2，镜像后输出电流变化幅值为 gm·vid。故 Rout ≈ 1/(gds2+gds4)，|A0| ≈ gm·Rout。若输出极点占优，fp ≈ 1/(2πRout·Cout)，则 fu ≈ |A0|fp ≈ gm/(2πCout)。Cout 含负载和寄生。用工作点提取 gm、gds，再与 AC 结果对照。偏差大时检查饱和裕量和镜像节点极点。

两级运放在第一级后接共源级和跨级补偿电容 Cc。在极点分裂充分、零点远离交越频率时，一级电流约为 gm1·vid，积分电流约为 sCc·vo，故 fu ≈ gm1/(2πCc)。用单位反馈环路增益 T 测量 |T|=1 时的 PM=180°+∠T，保留全部交越点和相位展开记录。另测正负压摆率、规定误差带内的建立时间及静态功耗。无有效交越不能判为通过。

每个工艺独立冻结器件映射、W/L 网格、指宽与并联数语义、电源、共模、负载、模型版本及合法 PVT 组合。先用人工参考设计验证规格可达。跨工艺比较同预算达标率，原始增益、带宽、功耗按工艺分表。禁止按节点比例直接缩放尺寸。

## 2. analog-artist-skills 的包结构与执行方式

[仓库](https://github.com/JPWang-OvO/analog-artist-skills)以目录为安装单位，保留 SKILL.md、references/ 和 agents/。两个入口都用 YAML 前言声明 name、description，正文按任务给出步骤、约束和复核方法。description 同时用于选择任务和排除误调用。

- [circuit-symbol-svg](https://github.com/JPWang-OvO/analog-artist-skills/blob/main/circuit-symbol-svg/SKILL.md) 先读端口和功能，渲染 references/symbol-style-reference.md 索引中的例图，再按目标接口绘制。可用浏览器或 Inkscape 检查。
- [virtuoso-drawing](https://github.com/JPWang-OvO/analog-artist-skills/blob/main/virtuoso-drawing/SKILL.md) 处理 OA 原理图、符号、阵列和手工调整回迁，明确排除单纯跑仿真与尺寸优化。工具调用服从实际 Virtuoso API，格距、字体和参考单元由项目提供。

市场应保留这种分工。正文描述工程步骤，示例按需读取，执行器绑定环境。安装时校验相对链接，更新前保存手工调整，重建后比较端口、连通性和渲染图。agents/ 目录本身不能证明有多代理调度能力。

## 3. CoLayout 的协作结构与布线流程

[项目说明](https://github.com/zyc649/CoLayout)与[安装文档](https://github.com/zyc649/CoLayout/blob/main/docs/zh/setup.md)给出的结构是 Windows 客户端管理画布、分区、权限和撤销，Agent 通过本机 HTTP API 操作工作区，远端 Linux 环境通过 SSH 接入，借助 Cadence SKILL 与 Virtuoso 交换版图。商业软件和 PDK 由使用方提供。

工程师确定匹配关系、布局分区和接口位置。Agent 在授权区内处理局部器件和模块内连线，再接顶层网络。先查几何规则和 PIN 连通性，人工确认后显式同步回 Virtuoso，运行正式 DRC/LVS。公开说明支持这种协作流程，未据此假设其采用特定全局布线算法。

建议分别为两套 PDK 建立器件样例库，验证 PCell 参数、朝向、端口形状、层用途、过孔包围和保护环。五管 OTA 先锁定差分对与镜像组，给输入线定义对称约束和允许接入点。跨区仅允许连接指定端口。将修改写入临时视图，比较 PEX 后两输入寄生电容差、输出电容、fu 和 PM。快速几何检查不能替代工艺规则文件、LVS 和后仿。

## 4. 2025–2026 年检索范围内的六篇预印本

入选论文均发表于 2026 年。下表提取方法，不将论文实验结果外推到 SMIC。

| 论文 | 核心方法 | 可验证的改动 |
|---|---|---|
| [Razavi-Bench · 2611.20935](https://arxiv.org/abs/2611.20935) | 图文单轮作答，参考解独立评分 | 将拓扑误读和推导错误分开记录 |
| [AnalogMaster · 2604.20916](https://arxiv.org/abs/2604.20916) | 结合上下文示例和意图推断生成网表，再搜索参数并布局布线 | 图转网表后先核对端口与器件连接，再允许优化 |
| [AgenticSizing · 2609.25873](https://arxiv.org/abs/2609.25873) | 分解功能块与子结构，提取设计知识，由规划器协调多代理 | 显式记录共享偏置和尺寸绑定，比较单代理与分工方案 |
| [AnalogScout · 2610.37319](https://arxiv.org/abs/2610.37319) | 复用已验证设计，局部 gm/Id 定尺寸，全局修正并全角验证 | 比较冷启动和同工艺历史解初始化的首次达标成本 |
| [LAMP · 2610.39882](https://arxiv.org/abs/2610.39882) | 按布局状态组合约束、放置、合法化和快速评估工具，可重划层次 | 允许仅重排失败区域，统计越界次数和布通率 |
| [APPlace · 2610.39515](https://arxiv.org/abs/2610.39515) | 联合优化器件位置和端口接入点 | 在相同边界下比较中心距离估计与实际接入点方案的过孔数、线长及寄生差 |

## 对本系统下一阶段（Skill 市场 / Subagent / 评测基准）的具体落地建议

### P0　先固定任务与评分器

独立维护 task.json，下面为字段示例，规格和工艺参数从已审核的本地版本读取。

```json
{
  "id":"ota5.smic110.v1", "track":"sizing",
  "pdk_ref":"smic110@local-v1", "dut_ref":"ota5@1",
  "bench_ref":"ota5_tb@1", "spec_ref":"ota5_110@1",
  "corners_ref":"qualified_110@1", "seed":7,
  "budget":{"corner_runs":200,"wall_s":3600}
}
```

每条规格包含 metric、analysis、unit、op、limit、conditions、reduce。一次候选在一个角执行一套固定分析计一次，失败重试也计数。评分器保留最终全角预算，独立重跑提交解。全部必测角和指标有效且达标才通过。输出每项最差角、裕量、首次达标次数、总耗时和失败原因。仿真不收敛、测量缺失、环境故障分别标记。报告成功数及总任务数，另列环境故障数。

### P1　发布最小 Skill 包

沿用 SKILL.md 的 name 和 description，新增独立 manifest.yaml，避免旧包无法读取。示例如下。

```yaml
id: analog.ota5.size
version: 0.1.0
entry: SKILL.md
requires: [pdk.lookup, sim.op, sim.ac]
permissions: [dut.read, candidate.write]
input_schema: schemas/task.json
output_schema: schemas/candidate.json
tests: [tests/ota5_smoke.json]
```

注册时核对版本、来源提交、文件摘要、许可与测试。resolve(id, version, capabilities) 返回可用包或缺失能力列表。市场不携带模型文件、规则文件、凭据和受限题库。旧包缺少权限声明时只提供文档。

### P2　按写权限拆分 Subagent

1. analyze(netlist_ref) → {blocks, matched_groups, shared_vars, assumptions}。只读网表，主控检查器件覆盖和绑定冲突。
2. propose(task_ref, state_ref, budget_left) → {base_rev, param_delta, prediction}。尺寸代理只交参数差量，主控校验单位、范围和共享变量，统一扣预算。
3. simulate(candidate_ref, corners) → {status, metrics, log_ref, waveform_ref}。执行器保存输入摘要与工具版本。评分器独占测试台和规格写权限，候选不能修改评分逻辑。
4. plan_layout(region_id, base_rev, allowed_nets, locked_instances) → {patch, checks}。拒绝过期版本、越界和触碰锁定对象的修改。审核后由主控提交，保留回滚点。

先在四个测试上用相同种子、预算、模型和起始网表比较固定脚本、单代理、分工代理。每组至少跑三个种子并逐次列结果。若分工仅增加调用成本且没有提高达标率或降低首次达标成本，保留单代理。版图阶段先选一个已通过前仿的 OTA，验收条件为无未授权修改、正式 DRC 无未豁免错误、LVS 一致、PEX 后全角达标，再扩展到两级运放。
