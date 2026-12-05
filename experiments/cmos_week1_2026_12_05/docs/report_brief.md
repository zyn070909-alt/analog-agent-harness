> 历史交接稿更新说明：原始实验室材料现已导入 results/lab/。DeepSeek 已完成真实工具调用，但两个会话都未产生合格自主改图候选；第13步实际错误为系统找不到 python。原稿中的首次实跑/待收包状态为当时记录，当前状态以项目README和lab_import_audit.json为准。

# 大创阶段汇报与 Gemini 交接稿

记录日期：2026-12-05。以下工程数据来自用户实际终端输出；新自主代理尚待实验室首次实跑。不能因报告写完而标记全部研究目标完成。

## 给 Gemini：我们在做什么

以宁在做模拟电路自动设计大创。目标是让LLM接收设计目标，调用工具生成或修改电路/版图，读取DRC、LVS和仿真反馈，再决定下一步。当前用SMIC 110nm CMOS反相器验证基础设施；今后研究LLM直接生成几何与LLM调用布局布线算法的差异，进一步探索GNN提供对称约束。

请将本稿与用户的 analog_project_results.zip 整理为10分钟阶段汇报。听众应能清楚区分已执行实验、开源阅读、计划、新增未实跑代码。保留数据、单位和限制。不要包装成已完成的全自动模拟IC设计平台。

DeepSeek模型已选 deepseek-v4.1-flash-1017，连接用户内网中转。新代码agent.py实现目标→模型JSON动作→文件/命令工具→观察→再次决策→报告的循环，支持日志、预算、中断恢复。已过8项本地测试；用户内网真实模型调用、实际EDA自主改进的成功率，必须等待本轮运行证据。协议字段不需要放入PPT，也不要在公开PPT放密钥、内网地址或PDK内容。

## 当前四项工作与证据

| 工作轴 | 已有证据 | 尚未达到 |
|---|---|---|
| 三个工程项目阅读与实践 | Bridge基础连接实践；VCO class_b/nmos demo生成；oa-git真实OA捕获和参数差异 | 未统一记录本地commit；VCO示例不是SMIC合格设计 |
| Harness与自动化 | DRC/LVS结构化执行结果；PEX与前后仿跑通；归档ZIP下载成功 | 旧finish_flow导出修复未完全合并；新模型循环尚待真实连接验证 |
| 算法与GNN路线 | 四个A*网格用例验证；ALIGN/MAGICAL/SymDetect阅读及实验设计 | 未做真实LLM A/B，未集成ALIGN或训练GNN |
| CMOS完整工程流程 | 修复单元LVS CORRECT，PEX，前后仿及6项指标 | 修复版DRC52条；模型尺寸/scale相关警告仍需核查，不能称signoff clean |

DRC旧版85条与修复版52条来自不同修订设计，不能将差值33条归因于LLM，更不能当A/B效果。原始M1_1修复后为0。原始单元LVS NOT COMPARED，修复独立单元inv_fix_KMHIBp已CORRECT。退出码0只是工具成功执行，不是验证通过。

## 三个工程开源项目：统一阅读结论

### Virtuoso Bridge Lite

官方仓库：https://github.com/Arcadia-1/virtuoso-bridge-lite

作用是让程序/Agent通过Python、SKILL或CLI操作Virtuoso/Spectre。它解决执行连接，不自动提供设计决策或保证电路正确。README入口为init、start、status；实现目录src/virtuoso_bridge。项目已有基础连接实践。本轮新代理允许通过shell调用本地工具；它不声称已经使用Bridge的全部API。批量SKILL直接调用Virtuoso与Bridge连接应在图中分别标清，不能混为每一步都走Bridge。

本项目借鉴：把EDA操作包装成机器可调用工具。接入要求：本地版本、会话状态、cds.lib、返回结构与错误处理明确。

### VCO Design Studio

项目地址：https://github.com/chloeyntu-byte/vco-design-studio

本地实测入口./launch catalog/project/generate。catalog只有class_b，变体nmos/tail；murphy报Unknown topology。补齐NumPy后，使用demo_a生成project/graph/binding/registers/circuit/tb/models等文件及哈希。输出明确synthetic_example、generated_not_simulation_qualified。网上README不替代本地catalog和当前commit。本次网页抓取未成功，阅读结论依赖实际本地CLI输出。

本项目借鉴：结构化项目、工艺绑定、网表/测试台生成与溯源。不声称完成真实SMIC VCO、真实振荡或相噪优化。

### oa-git

项目地址：https://github.com/wsunskyr/oa-git

本地实测init和capture --one-shot，将真实原理图导出为circuit.yaml、placement.yaml、manifest.json。修改PMOS宽度280n→560n后，fw/w和CDF派生量变化，electrical hash改变，placement hash不变。用户已手工恢复宽度，但没有提供恢复后第三次快照验证。本次网页抓取未成功，结论依赖实际CLI与diff输出。

本项目借鉴：可审查的电路状态、参数变更与实验溯源。此次使用diff -ru比较快照，不称为已验证其全部语义比较/回滚能力。

## 三个算法项目：与上述三项分开

| 项目 | 阅读结论 | 本项目位置 | 不能承诺 |
|---|---|---|---|
| ALIGN | 网表/约束/PDK输入，JSON/GDS输出；PDK适配包括规则、器件定义、参数翻译与原语配置 | 后续候选布局布线引擎 | 只写layers.json就能支持SMIC、直接DRC clean |
| MAGICAL | Python顶层组合约束生成、布局、布线、器件生成模块 | 算法模块与替代实现参考 | 完全黑盒、不需工艺适配 |
| SymDetect | GraphSAGE预测器件级对称约束，使用ALIGN/MAGICAL叶级子电路；依赖版本较旧 | 差分对/电流镜等后续电路的约束候选 | 分钟级训练、无需数据适配、直接提高后仿性能 |

官方来源：

- https://github.com/ALIGN-analoglayout/ALIGN-public （README Inputs/PDK/Outputs，阅读核验2026-12-05）
- https://github.com/magical-eda/MAGICAL （README Components/Constraints）
- https://github.com/PKU-IDEA/SymDetect （README Overview/Requirements/Datasets）

反相器适合验证工具链，不适合证明GNN对称识别收益。接入更复杂算法前，先完成同一PDK上可重复的最小对照。没有依据评价“近期维护更活跃”或给出未实测工程工时。

## 已测得的前后仿对照

| 指标 | 前仿 | 后仿 |
|---|---:|---:|
| VOH / V | 1.19075 | 1.19049 |
| VOL / V | 1.02687e-7 | 1.15781e-7 |
| tpHL / ns | 4.69006 | 4.71336 |
| tpLH / ns | 10.9492 | 10.9868 |
| rise / ns | 23.7927 | 23.8896 |
| fall / ns | 8.95715 | 9.02623 |

条件：n12/p12，W=280nm，L=130nm，VDD=1.2V，27°C，外接1pF；需从归档input.scs核对最终条件。前后仿完整摆幅与全部指标可测，均为True。后仿Spectre实际日志0 errors、14 warnings，不代表警告已解决。结果支持本次设置下寄生引起一定延时增加；不能外推为电路已优化或可流片。当前DRC未clean的PEX/后仿属于探索结果。

## 汇报框架：10页，约10分钟

| 页 | 只讲的一件事 | 推荐证据 | 时间 |
|---|---|---|---:|
| 1 | 目标：让LLM调用EDA并依据验证反馈迭代 | 一句话问题与实验对象 | 30秒 |
| 2 | 四项工作的当前完成边界 | 状态表，完成/未完成分开 | 45秒 |
| 3 | Agent、Harness、Bridge与EDA分别做什么 | 架构图，实际已用路径与待接路径区分 | 60秒 |
| 4 | 三个工程项目各解决一个问题 | Bridge、VCO、oa-git表及真实输出 | 75秒 |
| 5 | 可重复工具执行如何保留证据 | DRC/LVS JSON、输入哈希与运行目录 | 60秒 |
| 6 | 反相器连通性如何被验证 | 实际LVS CORRECT与提取4端口网表 | 60秒 |
| 7 | PEX后对波形和指标的影响 | 真实前后仿曲线与上表 | 75秒 |
| 8 | 算法/GNN阅读如何形成研究方案 | ALIGN/MAGICAL/SymDetect角色表 | 60秒 |
| 9 | 自主执行入口本轮实际达到什么 | 最新日志；未实跑则明确展示代码与测试范围 | 60秒 |
| 10 | 下一阶段可验收的最小实验 | 固定条件A/B设计与剩余问题 | 45秒 |

架构说明：Agent选择下一步；Harness组织执行、预算、状态和证据；Bridge把请求传到Virtuoso；Calibre/Spectre产生验证事实。Agent与Harness可在同一Python程序中实现，概念上职责不同。不能把Harness画成另一个LLM。

后续A/B：固定网表、W/L、端口、PCell、初始布局、M1/M2、设计规则与运行预算。先比较布线，A为LLM给路径，B为LLM给约束+网格算法求路径。统计连通率、DRC/LVS、线长、通孔、耗时、人工干预；多次重复，保存原始结果。更换优化目标和模型时另立实验。DRC/LVS clean后再做合格样本性能对照。当前四个A*用例是程序验证，不充当A/B样本。

## 演练稿

开场30秒：

“这周我以SMIC 110nm反相器为最小对象，搭建了从电路状态、EDA执行到验证结果的实验基础。已经取得独立修复单元的LVS CORRECT，完成PEX与前后仿对照；DRC仍有52条，因此目前是功能链路跑通，物理验证尚未收敛。现在补上DeepSeek自主决策入口，让模型能直接根据工具结果推进设计。”

现场演示控制在2分钟：先打开已有LVS报告和前后仿指标，再打开oa-git参数差异，最后展示自主Agent的真实动作与工具反馈。实时EDA超时就使用同次运行保存日志；未真实成功不能用模拟日志冒充。演示不依赖现场下载、安装或长时间调试GUI。

问：LLM之前接入了吗？

答：“之前是对话中规划、我执行命令；新增代理实现程序内模型调用和工具反馈循环。真实API及EDA自主实验的完成状态以本轮运行记录为准。”

问：与Codex相同吗？

答：“复用了目标驱动、读写代码、执行工具、反馈迭代的机制。目前是单项目原型，没有完整产品级隔离、GUI交互、多代理和广泛工具生态。”

问：DRC没过为什么还后仿？

答：“用于提前验证PEX和仿真数据链路，结果标为探索性。不能据此声称物理签核合格。”

问：创新在哪里？

答：“现阶段成果是可复核的集成与实验基础。研究问题是LLM配合专用算法是否比LLM直接给几何更可靠，目前尚无A/B结果，不先下结论。”

问：这三个工程项目是否都是自己开发？

答：“不是。它们是已有开源基础。我的工作是环境与接口整合、真实PDK反相器验证、结构化结果和新自主入口；贡献边界分别说明。”

## 给 Gemini 的制作要求与验收

1. 交付10页逐页PPT文案、每页讲稿、图表素材清单、2分钟演示脚本、5个答辩问答。可改善文字和排版，不能增加未执行成果。
2. 每页标题给出明确结论；正文不超过5个要点。使用真实网表、报告与波形，禁止以装饰示意图代替实验结果。
3. 代码说明点到关键接口、输入输出、执行状态、验证事实即可。不展示冗长终端排障史。
4. 公开版删除内网地址、用户名、密钥、专有PDK规则正文；保留项目/工具名称、必要参数与结果。
5. 所有数字带单位；所有“通过”“完成”“自主”都有对应证据。数据冲突回到同一版本输入与报告核对，不自行选择好看的数字。
6. 新Agent真实实跑后，把第9页替换为实际任务、步骤数、产生文件、DRC/LVS前后对照；失败也报告具体边界。
7. 不写“已全面实现Codex级自动设计”“DRC全部通过”“GNN已训练”“真实VCO性能已验证”“A/B证明算法优越”。

最后验收：用10分钟完整讲一遍；每个术语能用一句中文解释；每个数字知道来源；被问到未完成部分能直接回答。演练稿已经备好，口头演练与现场效果仍需本人执行。
