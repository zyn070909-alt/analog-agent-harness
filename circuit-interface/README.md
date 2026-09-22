# Circuit Interface

用于模拟电路自动设计项目中的电路参数写入、Spectre 仿真调用、结果提取与单次评估封装。

当前以 `TC2_stage` 作为第一版验证电路。

---

## 1. 接口目标

Circuit Interface 的作用，是把具体的 Virtuoso / Spectre 仿真过程封装成稳定、统一、机器可调用的接口。

当前稳定的单次评估链路为：

```text
parameters.json
→ run_once.py
    ├── update_params.py
    │   └── netlist/input.scs
    ├── run_simulation.py
    │   └── Spectre
    │       └── psf_python/
    └── extract_metrics.py
        └── metrics.json
→ run_manifest.json
```

对于上层 Harness 来说，只需要关心：

```text
parameters.json
→ run_once.py
→ metrics.json
→ run_manifest.json
```

Harness 不直接读取 PSF，也不需要知道 Spectre 结果文件的内部格式。

---

## 2. 当前职责

`circuit-interface/` 负责电路侧的单次评估，包括：

- 接收设计参数 `parameters.json`
- 将参数写入目标 Spectre 网表
- 调用 Spectre 执行仿真
- 读取本次新生成的仿真结果
- 提取电路性能指标
- 输出 `metrics.json`
- 生成本次运行记录 `run_manifest.json`
- 检查请求参数与 Spectre 实际使用参数是否一致
- 检查结果是否来自本次新仿真，避免误读旧 PSF

Circuit Interface 不负责：

- LLM 调用
- Prompt 设计
- 优化策略选择
- 多轮 Agent 调度
- Web 界面
- 多智能体系统

这些功能由上层 Harness 或后续模块负责。

---

## 3. 当前目录结构

仓库中保存：

```text
circuit-interface/
├── parameters.json
├── update_params.py
├── run_simulation.py
├── extract_metrics.py
├── run_once.py
└── README.md
```

真实 Virtuoso / Spectre 仿真环境中还需要：

```text
circuit-interface/
└── netlist/
    └── input.scs
```

运行过程中会生成：

```text
circuit-interface/
├── psf_python/
├── metrics.json
└── run_manifest.json
```

其中 `netlist/input.scs`、PSF、日志和运行结果可能依赖本地工艺环境，不应直接作为通用仓库文件处理。

---

## 4. 输入接口

当前输入文件：

```text
parameters.json
```

第一版支持三个设计变量：

```json
{
  "Ib": "1.2u",
  "Cc": "3.0p",
  "Rz": "650"
}
```

含义：

- `Ib`：偏置电流
- `Cc`：米勒补偿电容
- `Rz`：补偿网络串联电阻

参数允许使用工程单位字符串，例如：

```text
1.2u
3.0p
650
2.2k
```

---

## 5. 参数写入

参数更新由：

```text
update_params.py
```

负责。

流程：

```text
parameters.json
→ update_params.py
→ netlist/input.scs
```

当前脚本会：

- 读取 `parameters.json`
- 定位 `Ib / Cc / Rz`
- 修改网表中的目标参数
- 检查目标参数是否正确匹配
- 避免修改无关电路内容

---

## 6. Spectre 仿真

仿真由：

```text
run_simulation.py
```

负责。

流程：

```text
netlist/input.scs
→ run_simulation.py
→ Spectre
→ psf_python/
```

真实实验室环境中需要：

- 可用的 Cadence / Spectre 环境
- 正确的工艺模型与许可证
- 正确生成的 `netlist/input.scs`
- 实验室 Slurm / Spectre 调用环境

Mac 本地仓库主要用于代码开发，不具备真实 Spectre 仿真条件。

---

## 7. 指标提取

指标提取由：

```text
extract_metrics.py
```

负责。

当前输出指标包括：

- Gain @ 1 Hz
- UGF
- Phase @ UGF
- PM
- IRN @ 10 Hz

结果写入：

```text
metrics.json
```

示例结构：

```json
{
  "circuit": "TC2_stage",
  "design_variables": {
    "Ib": 1.2e-6,
    "Cc": 3e-12,
    "Rz": 650.0
  },
  "metrics": {
    "gain_db_1hz": 111.879,
    "ugf_hz": 7160614.9,
    "phase_at_ugf_deg": -112.533,
    "pm_deg": 67.467,
    "irn_10hz_v_sqrt_hz": 1.81338e-6
  }
}
```

---

## 8. 单次统一评估接口

`run_once.py` 是当前 Circuit Interface 对上层暴露的主要入口。

它统一执行：

```text
parameters.json
→ update_params.py
→ run_simulation.py
→ extract_metrics.py
→ metrics.json
→ run_manifest.json
```

真实 Spectre 环境中运行：

```bash
cd circuit-interface
python3 run_once.py
```

成功后，上层模块只需要读取：

```text
metrics.json
run_manifest.json
```

---

## 9. run_manifest.json

`run_manifest.json` 用于记录一次仿真的执行状态。

当前主要记录：

- 本次运行状态
- 开始与结束时间
- 各步骤执行状态
- 请求参数
- Spectre 实际使用参数
- 提取指标
- 参数一致性检查
- 结果时效性检查

这样可以避免出现：

```text
参数已经修改
但 Spectre 没有真正重新运行
却读取了旧 PSF
并把旧指标当作新结果
```

的情况。

---

## 10. 与 Harness 的接口边界

整个项目当前按下面的边界拆分：

```text
LLM / Mock
    ↓
llm_action.json
    ↓
Harness
    ↓
parameters.json
    ↓
Circuit Interface
    ↓
run_once.py
    ↓
Spectre
    ↓
metrics.json
run_manifest.json
    ↓
Harness
```

### Harness 负责

```text
LLM / mock action
→ 解析 action
→ 校验参数
→ 决定 optimize / stop
→ 写入 parameters.json
→ 调用 run_once.py
→ 读取 metrics.json
→ 决定下一步
```

### Circuit Interface 负责

```text
参数
→ 网表
→ Spectre
→ PSF
→ 指标
```

因此：

> Harness 不直接读取 PSF。

PSF 的具体读取方式被封装在 Circuit Interface 内部。

即使未来 PSF 读取方法发生变化，只要：

```text
parameters.json
→ run_once.py
→ metrics.json
→ run_manifest.json
```

这个接口保持稳定，Harness 就不需要修改。

---

## 11. 当前开发状态

目前已经完成：

```text
参数 JSON
→ 自动修改网表
→ 自动调用 Spectre
→ 自动生成新结果
→ 自动提取指标
→ metrics.json
→ run_manifest.json
```

并已经建立上层：

```text
harness/
```

用于后续实现：

```text
LLM 输出
→ Harness 调度
→ Circuit Interface
→ 仿真结果
→ 下一轮决策
```

当前 Harness 第一版暂时使用 mock JSON，不接真实 GPT / DeepSeek API。

---

## 12. Git 与运行文件

建议提交到 Git：

```text
parameters.json
update_params.py
run_simulation.py
extract_metrics.py
run_once.py
README.md
```

不建议提交真实运行产生的：

```text
psf_python/
metrics.json
run_manifest.json
spectre.out
仿真日志
临时备份文件
完整 PDK
许可证文件
账号、密码、token
```

具体忽略规则由仓库 `.gitignore` 管理。

---

## 13. 当前阶段原则

当前项目优先保证接口稳定：

```text
parameters.json
→ run_once.py
→ metrics.json
→ run_manifest.json
```

在这个接口跑稳之前，不在 Harness 中加入：

- PSF 直接解析
- 多个 LLM
- 多智能体
- Web
- 新电路
- 复杂 Prompt

后续再逐步扩展优化器和真实 LLM。
