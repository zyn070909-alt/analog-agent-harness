# 上午交接说明

## 交付状态

- 工具目录：`repro_tools/`
- 分支：`feat/repro-tools-20261121`
- PR：https://github.com/zyn070909-alt/analog-agent-harness/pull/2
- 当前仓库工具提交：`e7e97f5`
- 本次改进提交：88627f7
- 依赖：Python 3.8+，仅标准库
- 测试：17/17 PASS
- 真实 Spectre：留待下午

## 一条启动命令

```bash
python3 tools/repro/repro_cli.py run \
  --spec tools/repro/examples/repro_spec.example.json \
  --runner tools/repro/examples/fake_run_once.py \
  --workdir tools/repro/examples/demo_workdir \
  --baseline tools/repro/examples/metrics_baseline.json \
  --output /tmp/repro_demo.json \
  --report /tmp/repro_demo.md
```

## 本次改进

1. 主案例必需字段已明确，删除 Cc、Rz、CL、温度或 VDD 会进入 `needs_review`。
2. 新增 `convert` 子命令和字段映射示例，支持从已有 `circuit_spec.json` 转换为统一规格。
3. 所有数值统一转换为 SI；`1000 nV/sqrt(Hz)` 转为 `1e-6 V/sqrt(Hz)`，不支持单位直接拒绝。
4. `run` 会迁移旧 metrics/manifest，要求新文件、成功 manifest、参数一致性和结果新鲜度。
5. `run` 会核对 manifest 的实际参数和 `metrics.design_variables`。
6. 支持将确认的偏置写入 parameters.json，并将测试条件映射到网表参数。
7. 新增 PSF AC/noise 导出，真实运行会自动导出曲线供 BW/UGF/PM 提取。
8. 新增 runner 不生成新结果、旧 metrics 存在时失败的测试。
9. 新增主案例配置 `examples/tc2_stage.main_spec.json`。

## 输入输出示例

- 主案例配置：`examples/tc2_stage.main_spec.json`
- 主案例校验输出：`examples/tc2_stage.main_spec.validation.json`
- 已有规格源：`examples/circuit_spec.example.json`
- 字段映射：`examples/field_mapping.example.json`
- 转换结果：`examples/converted_repro_spec.json`
- 合法规格：`examples/repro_spec.example.json`
- 缺项规格：`examples/repro_spec.missing.json`
- 人工基准：`examples/metrics_baseline.json`
- 新结果：`examples/metrics_candidate.json`
- 提取结果：`examples/extracted_metrics.output.json`
- 比较 JSON/Markdown：`examples/comparison_report.json`、`examples/comparison_report.md`
- 端到端样例：`examples/run_demo.output.json`、`examples/run_demo_report.md`

## 真实运行命令

```bash
python3 tools/repro/repro_cli.py run \
  --spec tools/repro/examples/tc2_stage.main_spec.json \
  --runner circuit-interface/run_once.py \
  --workdir circuit-interface \
  --baseline /path/to/manual_baseline.json \
  --output /path/to/result.json \
  --report /path/to/report.md
```

## 叶柳下午需要补的字段

- `test_conditions.load_capacitance_f.value`、`unit`、`confirmed`
- `test_conditions.vdd_v.confirmed`
- `model.name`、`model.corner` 和工艺来源确认
- 所有尺寸项的最终值、单位和确认状态
- `Ib`、`Cc`、`Rz` 最终值、单位和确认状态
- 温度、输入幅度、负载条件及确认状态
- `measurement.differential`
- `measurement.normalization`
- `measurement.phase_unwrap`
- `measurement.noise_unit`
- 五项 tolerance
- 人工基准 AC 数据和噪声数据
- 真实 `run_once.py`、`metrics.json` 和 `psf_python/` 路径
- 真实网表参数名映射：`temperature`、`VDD`、`CL` 等

## 已知未完成

- 真实 Spectre 仿真留待下午。
- `tc2_stage.main_spec.json` 当前为 `needs_review`，因为 CL 缺失且 VDD 未确认。
- 真实 `circuit_spec.json` 的字段路径需按 `field_mapping.example.json` 调整后转换。
- PSF 导出依赖实验室环境中的 `psf` 命令。
- 差模归一化需确认 Extractor 是否已完成输入幅度归一化。
