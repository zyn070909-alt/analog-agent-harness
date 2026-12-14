# Analog-Agent-Harness 团队交接说明（HANDOFF）

> 更新日期：2026-12-10  
> 当前交接分支：`feat/rust-ic-agent-stage3`（基于 `origin/main` 同步远端最新 Stage 1 / 2 / 3A / 3B 源码）

---

## 1. 当前版本状态总览

本分支已将远端工程服务器 `/home/RFRL39/ic-agent-audit` 的最新 Rust `ic-agent` 源码与文档完整同步至 GitHub，包含以下四个阶段的核心能力：

| 阶段 | 核心工具 / 模块 | 当前状态 |
| --- | --- | --- |
| **Stage 1（安全执行与 OA 原语）** | `src/workspace_tools.rs`、`src/bridge.rs`、`src/bridge/set_instance_params.il` | 已完成；支持安全克隆候选单元、器件参数修改、强制 DB 回读校验、零误改原基准 |
| **Stage 2（商业 EDA 真实闭环）** | `src/eda_flow.rs`（`run_calibre_flow`、`run_spectre_compare`） | 已完成；隔离目录跑通 Calibre DRC/LVS/PEX 与 Spectre 前后仿真对比及结构化解析 |
| **Stage 3A（模拟感知布线）** | `src/analog_router.rs`（`analog_route_layout`） | 已完成网格版；支持多层曼哈顿网格布线、通孔惩罚、敏感网络隔离、对称误差与寄生代价评分及 SKILL 预览 |
| **Stage 3B（GNN 网表对称与风险）** | `src/gnn_constraints.rs`（`gnn_analyze_netlist`） | 已完成；3 层异构图前向传播，自动识别差分对/电流镜/偏置镜对称对与敏感网络风险权重，输出可直接喂给路由工具 |

详细架构与实测记录见 [`docs/stage3_gnn_router_and_opensource_digest.md`](docs/stage3_gnn_router_and_opensource_digest.md)。

---

## 2. 核心源码目录结构

```text
src/
├── main.rs                  # CLI 与 Web 服务入口
├── runtime.rs               # Agent 调度循环、会话持久化、上下文压缩与工具注册
├── runtime_tests.rs         # 核心单元测试（Linux 实测 55 项全通过）
├── web.rs                   # 三栏实时 Web 工作台后端（含 scoped noVNC 集成）
├── static/                  # 工作台前端（index.html / workbench.css / workbench.js）
├── workspace_tools.rs       # 受控文件读写、检索与命令执行原语
├── bridge.rs                # Virtuoso Bridge 认证通道、安全复制与参数修改原语
├── bridge/                  # CIW 检视与 SKILL 参数写入脚本
├── eda_flow.rs              # Calibre DRC/LVS/PEX 与 Spectre 前后仿真结构化闭环
├── analog_router.rs         # Stage 3A：确定性模拟感知多层布线器
├── gnn_constraints.rs       # Stage 3B：GNN 网表对称约束与寄生风险预测
├── opamp.rs / opamp/        # SMIC55 运算放大器仿真与尺寸优化流程
├── opamp_oa/                # OpenAccess 原生绘制/读取/网表/仿真脚本
├── discovery.rs             # 工艺与工程环境探测
└── skills.rs                # 领域技能（skills/）加载与解析
```

---

## 3. 本地编译与测试

在安装了 Rust 工具链的机器上（macOS / Linux）：

```bash
# 严格编译检查（将 warning 视为错误）
RUSTFLAGS="-D warnings" cargo check --locked

# 运行全部单元测试
cargo test --locked
```

---

## 4. 远端工程服务器运行说明

- **服务器地址**：`RFRL39@10.161.120.118`（需配置 SSH 密钥）
- **远端源码目录**：`/home/RFRL39/ic-agent-audit`
- **远端工程目录**：`/home/project/SMIC110MMRF/ZYN`（注意：**严禁修改基准单元 `inv_fix_KMHIBp`**）
- **五项核心运行服务**：
  1. `Xvnc :55`（监听 `127.0.0.1:5955`）
  2. `Cadence Virtuoso CIW`（`DISPLAY=:55`）
  3. `Virtuoso Bridge` 认证守护进程（`VB_HARNESS_RESOURCES=/home/RFRL39/.virtuoso-bridge/fengjiaxuan/virtuoso_bridge_RFRL39/lenovo/virtuoso_bridge`）
  4. `noVNC`（监听 `127.0.0.1:6080`，`GET /vnc.html` 应返回 200）
  5. `ic-agent web`（监听 `127.0.0.1:8765`，`GET /` 应返回 200）
- **环境变量约定（严禁将密钥写入代码或提交到 Git）**：
  - `IC_AGENT_BASE_URL`：大模型兼容 OpenAI 接口地址
  - `IC_AGENT_MODEL`：推理模型名
  - `IC_AGENT_API_KEY`：从远端 `~/.config/ic-agent.key` 读取，勿打印或提交
  - `DISPLAY=:55`
  - `IC_AGENT_VNC_URL=http://127.0.0.1:6080/vnc.html?autoconnect=true&resize=scale`
  - `IC_AGENT_VNC_PROJECT=/home/project/SMIC110MMRF/ZYN`

---

## 5. 已验证关键实测数据（可直接用于报告/PPT）

- **单测与构建**：Linux 55 项单元测试全通过（`-D warnings`）；macOS `--locked` 构建检查通过。
- **SMIC 110nm 反相器全自主闭环**：
  - PMOS 宽度 `280 nm → 560 nm`，原基准零改动，LVS `CORRECT`，PEX 提取 `45R / 80C`；
  - Spectre 前后仿均 `0 Error`：`tpLH` 由 `10.987 ns → 5.636 ns`（提速 48.7%），`Rise` 由 `23.890 ns → 12.306 ns`（提速 48.5%）。
- **SMIC 55nm 运算放大器（`basic_opamp`）**：
  - DC/AC 真实仿真（基准 trial 1 → 最优 trial 4，4 轮迭代）：低频增益 `35.93 → 39.17 dB`，UGB `47.68 → 50.37 MHz`，相位裕度 `87.63° → 80.63°`，电源电流 `77.09 → 77.67 µA`，输出直流 `0.687 → 0.700 V`，Spectre 均 `0 Error`；
  - Stage 3B GNN 对称识别：差分对 `MN1/MN2`（相似度 `0.999319`）、有源负载镜 `MP1/MP2`（`0.999680`）、偏置镜 `MNTAIL/MNREF`（`0.999406`），对称网络对 `vinp/vinn`；
  - Stage 3A/3B 布线对比（8 网表引脚网格）：寄生代价由标准 A* 的 `131.291` 降至 `97.706`（降低 **25.6%**），通孔数由 `6` 降至 `2`。

---

## 6. 接手后的优先冲刺清单（3 天目标）

1. **【P0】将 Stage 3A/3B 真实接入 OA 版图与运放闭环**：
   - 将 `analog_route_layout` 的 SKILL 输出落地为 PDK 合法的 OA 金属走线与通孔（补齐 PDK-aware via 生成与 OA 写回）；
   - 在 SMIC 55nm 运放上跑通自动尺寸调优 + 版图更新 + Calibre/Spectre 闭环验证。
2. **【P1】补齐真实对照实验（Ablation）**：
   - 在 3–5 个典型任务上对比“纯 LLM 写 SKILL 脚本”与“本系统结构化原语闭环”的单轮成功率、报错/卡死次数与后仿指标。
3. **【P2】固化答辩展示素材**：
   - 截取三栏工作台与 Virtuoso 实时版图高清截图；
   - 录制 2 分钟一镜到底实时演示视频。
