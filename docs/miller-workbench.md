# SMIC55 Miller 工作台

本功能用于实验室两级 Miller OTA 的 TT 实验。浏览器调用 Rust 工作台，模型选择 `run_miller_closure` 并给出四项指标。Rust 按固定顺序运行诊断、八次固定寄生筛选、OA 放置与布线、回读、前仿、LVS、xRC、DRC、后仿和指标复核。该流程不需要 Python 模拟模型或转发工具调用。它复用现有 SMIC55 模板，不能处理任意拓扑。模型与工具状态 complete 或 ok 只代表执行完成。

## 启动

在 Linux 工程所有者的 EDA 环境中执行 `cargo build --locked` 和 `cargo test --locked`。设置模型地址、模型名、运行端密钥、Bridge 对应 DISPLAY 和 IC_AGENT_MILLER_PROFILE 后，执行 `scripts/start_miller_web.sh`。密钥只在运行端提供。工作台监听回环地址 8767。可选设置 IC_AGENT_VNC_URL 指向 SSH 隧道映射的 noVNC 服务。使用独立会话目录。不要把该服务暴露给未授权用户，它允许执行工程命令。

## 私有配置

不设置 IC_AGENT_MILLER_PROFILE 时不注册工具。配置目录必须为绝对路径，包含受信任的可执行模板。限制为工程管理员维护。不要从模型输出加载模板。仓库不分发工艺规则、模型或项目私有 OA 数据。

- project 保存本地工程的规范绝对路径。只允许本地绑定，拒绝其他工程及 SSH 会话。
- base.json 为 R5 的 diagnose_postlayout 输入，含前后仿目录、PEX、DRC、单元名和电压偏移复核阈值。search.json 为 optimize_circuit_params 输入，使用 MP3.w 和 XCC.lf，单位 µm，包含 R5 提取网表和后仿测试台路径。模型的四个目标覆盖默认约束。
- 布局基于已验证的 miller_auto_6djw60qt。place.il、draw.il、source.cdl、post.scs 及 run.drc 取自该候选，保留原始文件编码。顶层名作为替换标记。依赖工程中的 AnalogHarnessOpamp_G1hXDs0F 库和 ic_agent_runs/zyn_miller_selfhealed_r3/work/pre_cand.scs。模板的尺寸及坐标格式与 src/miller.rs 绑定。更换模板必须重新验证。支持 MP3 宽度 35–46 µm、补偿电容指长 15–30 µm，超出范围会中止。
- 每次生成新的 ma_ 单元和 ic_agent_runs/miller_ 目录。stage 记录最近成功写出的阶段，失败后先读该目录。没有自动删除或自动覆盖候选。不得将阶段记录当作中断后可直接重放写入的保证。

## 验收用语

> 请运行一次 SMIC55 Miller 完整优化，从 R5 筛选尺寸，新建 OA 候选并完成物理验证和前后仿。增益至少 65 dB，单位增益频率至少 20 MHz，相位裕度至少 50°，输出 0.45 到 0.75 V。只用集成闭环工具，报告是否可验收。

检查 summary.json 的 post_pass、review、warnings、signoff。固定寄生筛选不更新扩散几何和互连寄生，不能充当新版图后仿。结果始终不自动签核或替换基线。DRC 违规、偏置漂移、模型警告以及未覆盖的工艺角均需另行处理。

本次 Linux 实测共 121 项测试通过。真实工作台会话一次集成调用完成 8 轮筛选和新候选验证，后仿 69.98 dB、23.60 MHz、58.02°、0.623 V，LVS CORRECT，DRC 66 条，前后仿输出相差 484 mV，保留复核。
