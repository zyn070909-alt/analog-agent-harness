# 2026-09-08 TC2_stage 学习与自动化记录

> 项目：基于大语言模型与优化算法的模拟电路自动设计 Harness  
> 电路：Cadence Virtuoso `TC2_stage` 二级运放  
> 今日目标：从“人工看电路、人工读波形”推进到“Python 自动读取 Spectre 结果并输出 JSON”。

---

## 1. 今天完成了什么

今天的内容可以分成五部分：

1. 按真实 schematic 拆分 TC2_stage 的功能模块。
2. 学会在 schematic 上查看 DC Operating Point，并整理关键 MOS 工作点表。
3. 完成 `Ib` 和 `Rz` 参数实验，人工读取 Gain、UGF、Phase、PM、IRN@10Hz。
4. 解决 Virtuoso 操作问题：`Vout` 突然无法被选中。
5. 找到 Spectre 仿真目录、PSF 数据，并写出第一版 `extract_metrics.py`，能够自动读取参数和指标并生成 `metrics.json`。

---

# 2. TC2_stage 原理图结构拆分

## 2.1 完整原理图

![TC2_stage 完整原理图](../images/01_tc2_stage_full_schematic.png)

今天没有继续推完整公式，而是先严格按真实连线拆模块。

## 2.2 输入差分级

![输入差分对 M1/M2](../images/02_input_diff_pair_M1_M2.png)

确认：

- `M1`、`M2`：PMOS 输入差分对。
- `M1 gate -> in`，`M2 gate -> ip`。
- 两只管子的 source 共接，再连到 `M0`。
- `M0` 从 VDD 给输入对提供偏置电流。

## 2.3 cascode / 有源负载和一级高阻节点

![cascode 与有源负载核心](../images/03_cascode_active_load_core.png)

确认：

- `M3/M4`：PMOS cascode，gate 接 `Vbp1`。
- `M6/M8`：NMOS cascode，gate 接 `Vbn1`。
- `M7/M9`：底部 NMOS 有源负载支路。
- `M4` 与 `M8` 的公共节点是一级重要高阻节点，并且连到 `Rz-Cc` 补偿支路和第二级输入。

## 2.4 第二级增益级

![M10 与补偿支路](../images/04_second_stage_M10_compensation_branch.png)

![M5/M10 与 Vout](../images/05_second_stage_M5_M10_Vout.png)

确认：

- `M10`：第二级 NMOS 共源放大管。
- `M10 gate` 接一级高阻节点。
- `M10 drain` 接 `Vout`。
- `M5`：第二级 PMOS 有源负载，上接 VDD，下接 Vout。
- 第二级直流电流路径大致为 `VDD -> M5 -> Vout -> M10 -> GND`。

## 2.5 偏置网络

![偏置网络 M11-M16](../images/06_bias_network_M11_to_M16.png)

![偏置镜像与 cascode 偏置连接](../images/07_bias_mirror_and_cascode_connection.png)

主要偏置关系：

- `I1` 提供参考电流 `Ib`。
- `Vbp`：用于 PMOS 电流源类偏置，例如 M0。
- `Vbp1`：PMOS cascode 偏置，例如 M3/M4。
- `Vbn1`：NMOS cascode 偏置，例如 M6/M8，以及偏置支路中的对应管。

---

# 3. DC Operating Point

## 3.1 在 schematic 上显示工作点

![全图 DC Operating Point 标注](../images/08_dc_operating_point_full_view.png)

已经能够直接在 schematic 上查看：

- `id`
- `gm`
- `vds`
- `vdsat`

## 3.2 M10

![M10 工作点](../images/09_dc_op_M10.png)

读取：

- `id = 42.1958 uA`
- `gm = 759.047 uS`
- `vds = 2.19993 V`
- `vdsat = 80.0702 mV`

## 3.3 M4 / M8

![M4 与 M8 工作点](../images/10_dc_op_M4_M8.png)

- M4：`vds = -1.90654 V`，`vdsat = -74.0865 mV`，饱和裕量充足。
- M8：`vds = 60.6303 mV`，`vdsat = 122.946 mV`，当前工作点下饱和裕量不足。

## 3.4 M1 / M2

![M1/M2 工作点](../images/11_dc_op_M1_M2.png)

- M1：`id = -10.5844 uA`，`gm = 127.33 uS`，`vds = -455.89 mV`，`vdsat = -126.393 mV`。
- M2：`id = -10.5776 uA`，`gm = 127.289 uS`，`vds = -458.485 mV`，`vdsat = -126.351 mV`。
- M1/M2 电流和 gm 很接近，说明当前差分对基本平衡。

## 3.5 M5

![M5 工作点](../images/12_dc_op_M5.png)

- `id = -42.1956 uA`
- `gm = 261.505 uS`
- `vds = -1.10007 V`
- `vdsat = -226.719 mV`

## 3.6 今日工作点表

| MOS | 作用 | Id | gm | Vds | Vdsat | 状态 |
|---|---|---:|---:|---:|---:|---|
| M1 | 输入差分管 | -10.5844 uA | 127.33 uS | -455.89 mV | -126.393 mV | 饱和 |
| M2 | 输入差分管 | -10.5776 uA | 127.289 uS | -458.485 mV | -126.351 mV | 饱和 |
| M4 | PMOS cascode | -10.5776 uA | 193.748 uS | -1.90654 V | -74.0865 mV | 饱和 |
| M8 | NMOS cascode | 10.5776 uA | 115.697 uS | 60.6303 mV | 122.946 mV | 非正常饱和 |
| M5 | 第二级 PMOS 负载 | -42.1956 uA | 261.505 uS | -1.10007 V | -226.719 mV | 饱和 |
| M10 | 第二级 NMOS 放大管 | 42.1958 uA | 759.047 uS | 2.19993 V | 80.0702 mV | 饱和 |

记录时统一使用：

`电压裕度 = |Vds| - |Vdsat|`

---

# 4. Virtuoso 操作问题：Vout 无法选中

## 4.1 问题现象

![Vout 无法选择](../images/13_vout_selection_issue.png)

现象：

- 昨天点击 Vout 时整条 net 会变绿。
- 今天只有 Vout 无法被选中，但其他器件和节点正常。
- Spectre run 也没有报连接错误。

## 4.2 原因与解决

![Selection Filter 设置](../images/14_selection_filter_wire_fix.png)

原因：`Schematic Selection Filter` 中只勾选了 `instance`，没有勾选 `wire`。

解决：

1. 打开 `Selection Filter`。
2. 勾选 `wire`。
3. 点击 `Apply`。
4. 回 schematic 后 Vout 可以重新整条高亮。

这是今天非常值得记录的排错点：**节点选不中不一定是电路断线，也可能只是选择过滤器限制了 wire。**

---

# 5. AC / Noise 指标的人工读取

## 5.1 指标名称

| 英文 | 中文 |
|---|---|
| Gain | 低频开环增益 |
| UGF | 单位增益频率 / 0 dB 交越频率 |
| PM | 相位裕度 |
| IRN @ 10 Hz | 10 Hz 输入等效噪声 |

## 5.2 Ib = 1 uA 基准组

### Gain / UGF

![Ib=1u AC Gain](../images/15_ib1_ac_gain_ugf.png)

- Gain @ 1 Hz = `111.569 dB`
- UGF = `5.91414 MHz`

### Phase / PM

![Ib=1u Phase](../images/16_ib1_phase_at_ugf.png)

- Phase @ UGF = `-112.476 deg`
- `PM = 180 + phase = 67.524 deg`

### Noise analysis 设置

![Noise 扫频设置](../images/17_noise_analysis_frequency_setup.png)

![Noise 输入输出设置](../images/18_noise_analysis_input_output_setup.png)

Noise 配置：

- 扫频：1 Hz -> 1 GHz
- logarithmic
- 10 points/decade
- Positive Output Node：`/Vout`
- Negative Output Node：`/gnd!`
- Input Voltage Source：`/V1`

### IRN @ 10 Hz

![Ib=1u 输入等效噪声](../images/19_ib1_input_referred_noise_10Hz.png)

- IRN @ 10 Hz = `1.789 uV/sqrt(Hz)`

## 5.3 Ib = 5 uA 参数实验

只修改 `Ib: 1u -> 5u`，其他参数保持不变。

![Ib=5u AC Gain](../images/20_ib5_ac_gain_ugf.png)

![Ib=5u Phase](../images/21_ib5_phase_at_ugf.png)

得到：

- Gain @ 1 Hz = `111.685 dB`
- UGF = `10.8046 MHz`
- Phase @ UGF = `-99.68235 deg`
- PM = `80.31765 deg`

### Noise marker 的一次错误

![错误的 Data Point marker 读数](../images/22_ib5_noise_data_point_marker_misread.png)

最初使用 Data Point marker 得到一个明显异常的噪声值，因此重新检查 marker 使用方法。

### 正确做法

![Vertical marker @10Hz](../images/23_ib5_noise_vertical_marker_correct.png)

固定频率读值时，统一使用 **Vertical marker，Position = 10 Hz**，读取与曲线交点的 Y 值。

最终 Ib=5u：

- IRN @ 10 Hz = `2.0903 uV/sqrt(Hz)`

### Ib 参数对比

| 指标 | Ib=1u | Ib=5u | 变化 |
|---|---:|---:|---:|
| Gain @1Hz | 111.569 dB | 111.685 dB | 基本不变 |
| UGF | 5.91414 MHz | 10.8046 MHz | 明显提高 |
| Phase@UGF | -112.476° | -99.682° | 相位滞后减小 |
| PM | 67.524° | 80.318° | 提高 |
| IRN@10Hz | 1.789 uV/√Hz | 2.0903 uV/√Hz | 约增加 16.8% |

结论只按实际仿真记录：提高 Ib 后，带宽和 PM 提高，但低频输入等效噪声没有下降。

---

# 6. Rz 参数实验

## 6.1 Maestro 变量名确认

![Rz 变量](../images/24_maestro_Rz_design_variable.png)

Maestro 中变量名就是：`Rz`。

基准：`Rz = 600 ohm`。

第二组选择：`Rz = 1.2 kohm`，并保持 `Ib = 1u`、`Cc = 3.3p` 等其他参数不变。

## 6.2 Rz = 1.2 kohm 结果

![Rz=1200 AC Gain](../images/25_Rz1200_ac_gain_ugf.png)

- UGF = `5.90065 MHz`

![Rz=1200 Phase](../images/26_Rz1200_phase_at_ugf.png)

- Phase @ UGF = `-108.2774 deg`
- PM = `71.7226 deg`

![Rz=1200 Noise](../images/27_Rz1200_noise_10Hz.png)

- IRN @ 10 Hz 约为 `1.7893 uV/sqrt(Hz)`，基本没有变化。

### Rz 对比

| Rz | UGF | Phase@UGF | PM |
|---:|---:|---:|---:|
| 600 ohm | 5.91414 MHz | -112.476° | 67.524° |
| 1.2 kohm | 5.90065 MHz | -108.277° | 71.723° |

观察：

- UGF 变化很小。
- PM 有明显改善。
- Rz 对相位比对带宽更敏感。

### Rz / Cc 的区别

今天的直观理解：

- `Cc` 更像控制主极点、极点分裂和带宽。
- `Rz` 与 Cc 串联，更主要影响零点位置和相位。
- `Rz` 叫 `nulling resistor`，这里的 nulling 指的是调整或“消掉”不利零点，而不是把某个电压调成 0。

---

# 7. 集群任务提交：控制节点与计算节点分离

![Job Policy 中的 srun](../images/28_cluster_job_policy_srun.png)

学长提醒：实验室**控制节点和计算节点分离**，因此 Cadence 需要通过 Job Setup 提交仿真任务。

当前 Job Policy 中：

```bash
srun --cpus-per-task=3 --mem=3GB
```

含义：

- `srun`：通过 Slurm 启动/提交任务。
- `--cpus-per-task=3`：一个仿真任务申请 3 个 CPU 核。
- `--mem=3GB`：申请 3 GB 内存。

因此后续 Harness 不能只假设 `spectre` 在登录节点本地运行。真正自动化时要考虑：

`Python -> srun -> Spectre -> 计算节点 -> PSF 结果`

---

# 8. 找到 Spectre 仿真目录

## 8.1 Results 菜单没有直接打开目录的入口

![Results 菜单](../images/29_results_menu_no_open_results_directory.jpg)

这个 Virtuoso 版本中没有看到直接的 `Open Results Directory`，所以改为从 Spectre Output Log 中找路径。

日志确认工作目录：

```text
/home/RFRL39/simulation/EDA_OP_test/TC2_stage/maestro/results/maestro/ExplorerRun.0/1/EDA_OP_test_TC2_stage_1/netlist
```

结果目录：

```text
/home/RFRL39/simulation/EDA_OP_test/TC2_stage/maestro/results/maestro/ExplorerRun.0/1/EDA_OP_test_TC2_stage_1/psf
```

## 8.2 今天用过的终端命令

### 进入仿真目录

```bash
cd /home/RFRL39/simulation/EDA_OP_test/TC2_stage/maestro/results/maestro/ExplorerRun.0/1/EDA_OP_test_TC2_stage_1
```

### 查看当前目录

```bash
pwd
```

### 列出目录

```bash
ls
```

看到：

```text
netlist  psf
```

### 查看 psf 内容

```bash
ls psf
```

关键文件：

```text
ac.ac
noise.noise
dcOp.dc
dcOpInfo.info
designParamVals.info
spectre.out
```

### 查看设计变量定义

```bash
head -50 psf/designParamVals.info
```

### 查看设计变量实际数值

```bash
grep -A40 '^VALUE' psf/designParamVals.info
```

确认当前这一组：

- `Ib = 1e-6 A`
- `Cc = 3.3e-12 F`
- `Rz = 1.2e3 ohm`

### 查找 Cadence PSF 工具

```bash
which psf
```

输出：

```text
/opt/cadence/IC231/tools/dfII/bin/psf
```

### 查看 psf 帮助

```bash
psf -h
```

### 把 AC PSF 转成文本

```bash
psf -i psf/ac.ac | head -50
```

### 查找 Vout

```bash
psf -i psf/ac.ac | grep -n '"Vout"' | head
```

### 查看 AC 数据块

```bash
psf -i psf/ac.ac | sed -n '110,145p'
```

确认格式：

```text
"freq" 1.00000
...
"Vout" (378118. -23631.4)
```

即 AC 中保存的是：

- frequency
- Vout 实部
- Vout 虚部

### 查找 Noise 输入等效噪声

```bash
psf -i psf/noise.noise | grep -n -i 'in'
```

确认：

```text
"in" "V/sqrt(Hz)"
```

10 Hz 附近的数据中：

```text
"in" 1.78929e-06
```

与 ViVA 人工读取值一致。

## 8.3 一个终端操作问题

今天几次出现：把终端提示符或上一条命令的输出一起复制回终端，导致：

```text
command not found
syntax error
```

注意：只输入 `$` 后面的命令本身，不要复制：

```text
[RFRL39@RFRL39VMMACHINE ...]$
```

---

# 9. 第一版 Python 自动提取

代码文件：

```text
scripts/extract_metrics_v1.py
```

当前代码已经能够：

1. 调用 Cadence `psf` 工具读取二进制 PSF。
2. 从 `ac.ac` 读取 `freq + Vout(real, imag)`。
3. 自动计算 `Gain(dB)` 与 `Phase(deg)`。
4. 自动找到 0 dB crossing，得到 UGF。
5. 自动读取 UGF 附近的 phase，并计算 PM。
6. 从 `noise.noise` 读取输入等效噪声 `in`。
7. 自动读取 `IRN @ 10 Hz`。
8. 从 `designParamVals.info` 自动读取 `Ib / Cc / Rz`。
9. 生成统一的 `metrics.json`。

## 9.1 当前脚本结果

当前 PSF 对应：

- `Ib = 1u`
- `Cc = 3.3p`
- `Rz = 1200 ohm`

自动输出：

```text
Gain @ 1 Hz       : 111.569477 dB
UGF               : 5.900653e+06 Hz
Phase @ UGF       : -108.371998 deg
Phase Margin      : 71.628002 deg
IRN @ 10 Hz       : 1.789290e-06 V/sqrt(Hz)
```

人工 ViVA 与 Python 对比：

| 指标 | 人工 | Python |
|---|---:|---:|
| Gain @1Hz | 111.569 dB | 111.569477 dB |
| UGF | 5.90065 MHz | 5.900653 MHz |
| Phase@UGF | -108.277° | -108.372° |
| PM | 71.723° | 71.628° |
| IRN@10Hz | 1.78929 uV/√Hz | 1.78929 uV/√Hz |

UGF、Gain、Noise 基本完全对上；Phase / PM 有约 0.095° 的小差异，来自插值方式差异，目前可以接受。

## 9.2 当前 JSON

示例文件：

```text
data/metrics_example_Rz1200.json
```

内容结构：

```json
{
  "circuit": "TC2_stage",
  "design_variables": {
    "Ib": 1e-06,
    "Cc": 3.3e-12,
    "Rz": 1200.0
  },
  "metrics": {
    "gain_db_1hz": 111.56947722765958,
    "ugf_hz": 5900653.262286164,
    "phase_at_ugf_deg": -108.37199811539541,
    "pm_deg": 71.62800188460459,
    "irn_10hz_v_sqrt_hz": 1.78929e-06
  }
}
```

---

# 10. 今天做到的 Harness 最小接口

当前已经实现：

```text
Design Variables
Ib / Cc / Rz
        ↓
Spectre PSF Results
ac.ac / noise.noise / designParamVals.info
        ↓
extract_metrics_v1.py
        ↓
metrics.json
```

今天**还没有**实现：

- Python 自动修改 Ib/Cc/Rz。
- Python 自动生成/修改 netlist。
- Python 自动调用 `srun + spectre`。
- 自动等待 Slurm 任务结束。
- 自动循环多组参数。
- 接入优化器。
- 接入 LLM Agent。

这几个留到下一阶段。

---

# 11. 下一次建议从哪里继续

最自然的下一步是：

1. 检查 `netlist/input.scs` 中 `Ib / Cc / Rz` 是如何写入的。
2. 写 `run_simulation.py`，先实现“给一组参数 -> 改参数 -> 调 Spectre”。
3. 再接今天已经完成的 `extract_metrics_v1.py`。
4. 最后形成：

```text
参数输入
  ↓
自动仿真
  ↓
自动提取指标
  ↓
JSON
```

到这一步后，再考虑优化器和 LLM，而不是提前写完整 Agent。

---

# 12. GitHub 建议目录

```text
TC2_stage_2026-09-08_notes/
├── docs/
│   └── 2026-09-08_TC2_stage_learning_record.md
├── images/
│   ├── 01_tc2_stage_full_schematic.png
│   ├── 02_input_diff_pair_M1_M2.png
│   ├── ...
│   └── 29_results_menu_no_open_results_directory.jpg
├── scripts/
│   └── extract_metrics_v1.py
└── data/
    └── metrics_example_Rz1200.json
```

图片均按“序号 + 内容”命名，后续在 GitHub 上按学习顺序浏览比较方便。

---

## 补充：今日六项交付

### ① TC2_stage 模块划分图

见：[`TC2_stage_module_map.md`](./TC2_stage_module_map.md)

![TC2_stage 模块划分图](../images/30_tc2_stage_module_map.svg)

### ② 关键 MOS DC Operating Point 表

已在本文 DC Operating Point 部分整理 M1、M2、M4、M8、M5、M10 的 `id / gm / vds / vdsat / 工作状态`。

### ③ Ib 参数对比表

已记录 `Ib = 1u` 与 `Ib = 5u` 的 Gain、UGF、Phase@UGF、PM、IRN@10Hz。

### ④ Rz 参数对比结果

已记录 `Rz = 600Ω` 与 `Rz = 1.2kΩ` 的 UGF、Phase@UGF、PM，并说明 Rz 对零点和相位的主要影响。

### ⑤ 初版 JSON

见：`../data/metrics_example_Rz1200.json`

### ⑥ 人工仿真流程 → Harness 自动化流程

见：[`manual_to_harness_flow.md`](./manual_to_harness_flow.md)
