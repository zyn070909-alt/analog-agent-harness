# 上午交接说明

## 交付状态

- 工具目录：`repro_tools/`
- 分支：`feat/repro-tools-20261121`
- PR：https://github.com/zyn070909-alt/analog-agent-harness/pull/2
- 工具提交：e7e97f5
- 依赖：Python 3.8+，仅使用标准库
- 测试：7/7 PASS
- 真实 Spectre：留待下午

## 一条启动命令

离线样例：

```bash
python3 repro_cli.py run \
  --spec examples/repro_spec.example.json \
  --runner examples/fake_run_once.py \
  --workdir examples/demo_workdir \
  --baseline examples/metrics_baseline.json \
  --output examples/run_demo.output.json \
  --report examples/run_demo_report.md
```

接入真实电路接口时：

```bash
python3 tools/repro/repro_cli.py run \
  --spec <repro_spec.json> \
  --runner circuit-interface/run_once.py \
  --workdir circuit-interface \
  --baseline <manual_baseline.json> \
  --output <result.json> \
  --report <report.md>
```

## 已实现

1. 统一入口 `validate/extract/compare/run`。
2. 规格缺项、单位、确认状态检查，输出 `needs_review`。
3. 低频平台增益、3 dB BW、UGF、相位、PM、噪声提取。
4. 相位解缠、差模/归一化配置核对、噪声单位核对。
5. 逐项误差、容差、通过状态和 Markdown/JSON 报告。
6. 任一项失败即整体失败，不使用平均误差掩盖单项失败。
7. 小型脱敏 runner 验证规格检查、无有效交点、比较逻辑和错误输入。
8. `run` 会先校验规格，缺证据时停止，不跳过校验。

## 输入输出示例

- 输入规格：`examples/repro_spec.example.json`
- 缺项规格：`examples/repro_spec.missing.json`
- 人工基准：`examples/metrics_baseline.json`
- 新结果：`examples/metrics_candidate.json`
- 提取结果：`examples/extracted_metrics.output.json`
- 比较 JSON：`examples/comparison_report.json`
- 比较 Markdown：`examples/comparison_report.md`
- 端到端样例：`examples/run_demo.output.json`
- 端到端报告：`examples/run_demo_report.md`

## 叶柳下午需要补的字段

- `model.name`、`model.corner`、`model.confirmed`
- 每个尺寸的 `value`、`unit`、`confirmed`
- 每个偏置量的 `value`、`unit`、`confirmed`
- 测试条件：温度、VDD、输入幅度、负载条件及确认状态
- `measurement.differential`
- `measurement.normalization`
- `measurement.phase_unwrap`
- `measurement.noise_unit`
- `tolerance.gain_db`
- `tolerance.bw_hz`
- `tolerance.ugf_hz`
- `tolerance.pm_deg`
- `tolerance.noise`
- 人工基准 AC 数据：`freq_hz`、`gain_db`、`phase_deg`
- 新结果的 AC 数据或现有 Extractor 输出
- 真实 `circuit-interface/run_once.py` 路径和 `metrics.json` 路径

## 已知未完成

- 真实 Spectre 仿真留待下午完成。
- 差模归一化目前作为规格字段被核对并记录；若原始 PSF 未按输入幅度归一化，需要下午确认 Extractor 是否在写 `metrics.json` 前完成归一化。
- 真实 PSF 频响导入格式尚未与实验室最终版 Extractor 对齐；当前接受 `ac`、`ac_response` 或 `frequency_response` 数组。
- 当前 AC 样例是脱敏数据，不代表真实 TC2_stage 指标。