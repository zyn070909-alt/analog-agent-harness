# 人工仿真流程 → Harness 自动化流程

## 今天人工执行过的流程

```mermaid
flowchart LR
    A[在 Maestro 设置 Design Variables<br/>Ib / Cc / Rz]
    B[运行 Spectre<br/>AC / DC / Noise]
    C[ViVA 查看波形]
    D[手动放 Marker]
    E[人工读取<br/>Gain / UGF / Phase / PM / IRN]
    F[手工记录与参数对比]
    A --> B --> C --> D --> E --> F
```

人工阶段已经验证：

- **Gain @ 1 Hz**：来自 AC 的 `db20(Vout)`。
- **UGF**：AC 幅频曲线的 0 dB 交越频率。
- **Phase @ UGF**：在 UGF 处读取 AC 相位。
- **PM**：`180° + Phase@UGF`。
- **IRN @ 10 Hz**：Noise 分析中的输入等效噪声 `in`，固定在 10 Hz 读取。
- **DC Operating Point**：在 schematic 上查看 `id / gm / vds / vdsat`。

## 当前已经实现的自动化

```mermaid
flowchart LR
    A[现有 Spectre 结果目录]
    B[psf/ac.ac]
    C[psf/noise.noise]
    D[psf/designParamVals.info]
    E[extract_metrics.py]
    F[metrics.json]
    A --> B
    A --> C
    A --> D
    B --> E
    C --> E
    D --> E
    E --> F
```

当前 `extract_metrics.py` 已经可以：

1. 调用 Cadence 自带 `psf` 工具读取二进制 PSF 数据。
2. 从 `ac.ac` 提取 `freq + Vout(real, imag)`。
3. 自动计算 Gain @ 1 Hz、UGF、Phase @ UGF、PM。
4. 从 `noise.noise` 提取输入等效噪声 `in`，读取 IRN @ 10 Hz。
5. 从 `designParamVals.info` 自动读取 `Ib / Cc / Rz`。
6. 自动生成统一的 `metrics.json`。

## 下一阶段 Harness 目标

```mermaid
flowchart LR
    A[给定 Ib / Cc / Rz]
    B[Python 自动修改仿真参数]
    C[通过任务系统调用 Spectre]
    D[等待仿真结束并检查日志]
    E[extract_metrics.py 自动提取指标]
    F[生成 metrics.json]
    G[优化器根据目标生成下一组参数]
    A --> B --> C --> D --> E --> F --> G --> B
```

实验室控制节点和计算节点分离，后续自动运行需要考虑 Job Setup 中的任务提交，例如：

```bash
srun --cpus-per-task=3 --mem=3GB
```

## 当前自动化边界

### 已经自动化
- 读取 `Ib / Cc / Rz`
- 读取 AC / Noise PSF
- Gain、UGF、Phase@UGF、PM、IRN@10Hz 提取
- 生成 JSON

### 后续需要实现
- Python 自动修改 `Ib / Cc / Rz`
- 自动重新生成/调用 Spectre 仿真
- 自动检查仿真成功或失败
- 多组参数自动扫描
- 优化算法接入
- LLM 根据目标与历史结果调度优化过程

### 仍适合人工复核
- 高频 phase 曲线形状
- 零点移动是否明显
- 异常结果是否可信
- 器件工作点是否具有合理的电压裕度
