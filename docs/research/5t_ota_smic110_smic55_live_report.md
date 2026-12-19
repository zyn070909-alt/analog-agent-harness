# Wave 2B｜SMIC 110 nm 与 55 nm 五管 OTA 实测

2026-12-19，在实验室 Linux 主机的 `/home/zyn/ic-v3-live-5t` 完成。两种工艺均在扫描上限 12 µm 取得最高单位增益带宽。110 nm 的 UGB 提高 **48.9%**，55 nm 提高 **73.7%**。代价是静态电流分别增加 0.221 和 0.461 µA，相位裕度分别下降 1.57° 和 1.91°。这里只验证 TT 下的原理图级响应，未验证全局最优、失配、其他工艺角或版图寄生。

## 电路结构与测试条件

M1、M2 是 NMOS 差分对，M3、M4 是 1∶1 PMOS 电流镜，MT 是 NMOS 尾管。五管之外用 10 µA 理想电流源驱动二极管连接的 MB，MB 与 MT 的宽度分别为 5、10 µm。两只负载管各宽 10 µm，所有沟道长 0.5 µm。110 nm 用 n12/p12，55 nm 用 n12ll/p12ll。仿真脚本读取各自 configs/pdk_smic*.json 中的首条 TT 模型，温度 27 °C，电源 1.2 V，负载 1 pF。

输入正端电压增加时，M1 电流增加，经镜像使 M4 向输出提供更多电流，同时 M2 下拉电流减小。理想对称小信号下，两支路贡献相加，Δiₒ ≈ gₘΔvᵢ，故 A₀ ≈ gₘ(rₒ₂ ∥ rₒ₄)，主极点近似下 fᵤ ≈ gₘ/(2πCₒ)。固定偏置、增加输入管宽度有助于提高跨导。下表由波形计算，未用上述近似式代替仿真。

## PSF 复算结果

|工艺 nm|每只输入管 W (µm)|增益 dB|UGB MHz|PM °|开环 Vout V|Idd µA|闭环上升 ns|
|---:|---:|---:|---:|---:|---:|---:|---:|
|110|2|39.120625|23.724515|88.573559|0.810562|29.756455|14.066580|
|110|12|41.044744|35.331505|87.004985|0.809862|29.977201|9.327169|
|55|2|33.561744|19.247735|89.534944|0.719115|29.108267|17.364535|
|55|12|37.291568|33.441299|87.626906|0.717679|29.569589|9.990616|

- 开环两输入直流均为 0.75 V。由 op.dc 读取输出和 −I(VDD:p)，含偏置支路。正端 AC 幅值 1 V，负端交流接地。ac.ac 从 1 Hz 扫至 10 GHz，每十倍频程 100 点。A = Vout/(Vp−Vm)，用 20 log₁₀|A(1 Hz)| 估计直流增益。
- 首次跨越 0 dB 的两点取 α = G₁/(G₁−G₂)，fᵤ = f₁(f₂/f₁)^α。PM = 180° + arg A₁ + α arg(A₂/A₁)，按单位负反馈估算，未做独立 STB 测量。
- 闭环将负端接输出，正端在 100 ns 从 0.75 V 上升至 0.76 V，边沿 100 ps。瞬态运行 1 µs，最大步长 200 ps。对 tran.tran.tran 的首末输出差取 10% 和 90% 阈值，在首次跨越处线性插值，计算 t₉₀−t₁₀。表中小数位用于复核计算。

## 构建与优化

服务器直连远端超时，经本机中转 Git 浅克隆，在 Linux 核对 origin/feat/v3-multiproject-tracing-subagent 的提交为 `2949c9714803fa8f3cce87f733a187dbf3a4a73f`。用 `cargo build --offline --bin ic-agent` 构建未改动的源码，开发版构建耗时 29.11 s。随后使用测试专用适配器。每种工艺约束 PM ≥ 65°，最大化 UGB，依次评估 W = 2、4.5、7、9.5、12 µm。独立的 delegate_with 测试通过，两种工艺各 5 次，均返回 0 次 Spectre 错误。

## 运行时追踪与边界

第二轮由 Rust 测试构造工具请求，经过 process_tool、execute、delegate_schematic_optimization 和优化器。运行时自动生成 tool_call → subagent → 5 个 spectre。逐条检查了父 ID、状态及返回的 trace_span_id。两种工艺共 20 份最终仿真日志均为 0 errors、0 warnings。每个 spectre 时长包括 Python 启动、两次 Spectre 调用及 PSF 解析，独立计时使用 Rust Instant。两轮共用各尺寸目录，保留的是第二轮波形。

测试在 run_spectre_sim 入口用 cfg(test) 接入 sim.py，按工艺和宽度生成网表并调用真实 Spectre。未覆盖默认远程执行器、内置指标解析或模型自主选工具，model_steps 为 0。五字段结果保存在 observation 中，RunTrace 只保存调用摘要。服务器证据在 runs/ota_5t_smic{110,55}/chain/ 的 traces 与 observation-000001.json，各尺寸子目录保留 ol.raw 和 cl.raw。

### SMIC 110 nm

RunTrace 总计 22510 ms，子代理 22505 ms。各次 spectre 记录为 [6637, 1685, 6332, 1496, 6351] ms，独立计时为 [6637, 1685, 6332, 1496, 6351] ms，最大绝对差 0 ms。

追踪节选保留前三个 span 的关键字段，随后给出 observation 中的完整 result。

```json
{
  "trace_id": "1797689189775876944-1093574-110",
  "spans": [
    {
      "kind": "tool_call",
      "span_id": "1797689189778350612",
      "parent_span_id": null,
      "duration_ms": 22505,
      "status": "ok"
    },
    {
      "kind": "subagent",
      "span_id": "1797689189778389243",
      "parent_span_id": "1797689189778350612",
      "duration_ms": 22505,
      "status": "ok"
    },
    {
      "kind": "spectre",
      "span_id": "1797689189778864414",
      "parent_span_id": "1797689189778389243",
      "duration_ms": 6637,
      "status": "ok"
    }
  ]
}
```

```json
{
  "best_params": {
    "w": 12.0
  },
  "iterations": 5,
  "metrics": {
    "gain": 41.04474437204816,
    "idd": 29.9772006604851,
    "out": 0.8098624455915654,
    "pm": 87.00498515291633,
    "rise": 9.32716914751004,
    "ugb": 35.33150466610418
  },
  "spectre_errors": 0,
  "trace_span_id": "1797689189778389243"
}
```

### SMIC 55 nm

RunTrace 总计 9862 ms，子代理 9858 ms。各次 spectre 记录为 [2054, 1929, 1812, 2165, 1895] ms，独立计时为 [2054, 1929, 1812, 2165, 1895] ms，最大绝对差 0 ms。

追踪节选保留前三个 span 的关键字段，随后给出 observation 中的完整 result。

```json
{
  "trace_id": "1797689212288236348-1093574-55",
  "spans": [
    {
      "kind": "tool_call",
      "span_id": "1797689212289208758",
      "parent_span_id": null,
      "duration_ms": 9858,
      "status": "ok"
    },
    {
      "kind": "subagent",
      "span_id": "1797689212289219907",
      "parent_span_id": "1797689212289208758",
      "duration_ms": 9858,
      "status": "ok"
    },
    {
      "kind": "spectre",
      "span_id": "1797689212289370930",
      "parent_span_id": "1797689212289219907",
      "duration_ms": 2054,
      "status": "ok"
    }
  ]
}
```

```json
{
  "best_params": {
    "w": 12.0
  },
  "iterations": 5,
  "metrics": {
    "gain": 37.29156833705246,
    "idd": 29.56958913646068,
    "out": 0.7176788427130578,
    "pm": 87.62690586895566,
    "rise": 9.990615673294029,
    "ugb": 33.44129896195143
  },
  "spectre_errors": 0,
  "trace_span_id": "1797689212289219907"
}
```
