# 本机追加工作与操作入口

本机可先完成共源级真实 AI 提取，生成候选规格和确认模板，无需模型库或 Spectre。当前没有有效本机密钥配置，因此真实调用尚未进行。其他本机代码、测试和演示材料已完成。

## 配置并验证 DeepSeek

在终端的仓库根目录执行；密钥输入隐藏，保存到本机私有目录，不进入 Git。

```bash
python3 tools/stage_delivery/local_ai.py setup
python3 tools/stage_delivery/local_ai.py check --output "$HOME/analog-local-ai-check-1126"
```

第二条命令会发起真实调用，输出目录必须不存在。成功返回 `RETURNED_PENDING_REVIEW` 表示获得候选结果并停在人工审核，不表示电路仿真或语义验收通过。检查输出中 `task/review/rule_report.json`、`candidate_spec.json` 和 `confirmation.template.json`。不要上传私有配置或 deepseek.key。终端首次设置后的密钥不会再进入命令历史。

默认配置为 `~/.config/analog-agent-harness/llm_config.json`。如已有配置，setup 拒绝覆盖；可以直接运行 check。API 余额、网络和密钥有效性以真实调用为准。若再次出现证书错误，提供可信 CA 文件，通过 `setup --ca-bundle /absolute/path/ca.pem` 建立另一私有配置，或编辑现有配置中的 ca_bundle。不得关闭证书校验。

模型默认使用 `deepseek-flash`，与实验室已有配置保持一致，参考 [DeepSeek 官方调用示例](https://api-docs.deepseek.com/api_samples/chat_curl/)。如平台模型名变化，可以在 setup 时通过 `--model` 指定。配置保存本身不调用 API。

## AI 异常边界

已覆盖：缺字段仍需人工补充；错误单位族拒绝；不存在的证据编号拒绝；无效 JSON 在构建和仿真前停止；论文缺少单点值时，即使模型引用真实编号也不能补造尺寸。该约束通过证据包 unavailable_fields 显式声明，不代替所有自然语言语义审核。其他证据未设置这一元数据时仍需人工核对。

共源级论文证据只有供电和负载的明确单点值，尺寸、偏置、温度、模型与 AC 幅度留待实验室材料人工确认。人工补充与论文直接提取的来源分开记录。

## 自动汇总实验结果

准备清单文件，expected_commit 填完整源码 SHA，path 填本轮任务目录。每案例一条。历史归档使用 scope=archived；不得标成 new_run。

```json
{
  "expected_commit": "完整源码提交号",
  "tasks": [
    {"case_id": "tc2_stage", "path": "/absolute/private/path/tasks/tc2_stage", "scope": "new_run"},
    {"case_id": "miller_4_3_2", "path": "/absolute/private/path/tasks/miller_4_3_2", "scope": "new_run"},
    {"case_id": "diode_load_cs_4_3_1", "path": "/absolute/private/path/tasks/diode_load_cs_4_3_1", "scope": "new_run"}
  ]
}
```

```bash
python3 tools/stage_delivery/summarize_runs.py --manifest /absolute/private/path/summary-input.json --output /absolute/private/path/new-summary
```

工具读取任务记录、调用账本、运行结果和比较文件，生成 summary.json、summary.csv、summary.md。TC2、Miller 要求完整五项，共源级只要求 gain_db。缺文件、版本不符或缺少成功的仿真记录不能判 PASS。fixture 回归与真实 AI 标记分开；所有失败调用计入表格。历史记录不计入本轮三个案例通过。版本来自准备工具写入的 input_manifest，是运行记录，不是独立可信证明。工具不执行仿真，也不验证原始 PSF 内容。

输出中有未验证项时返回 2，仍保存结果表。汇总文件包含本地路径，原始输出保留私有；共享前脱敏。

## 演示材料

打开同目录 `STAGE_OVERVIEW.html`，无需联网。内容包括框架流程图、三个案例、归档对照结果和明天验收目标，可直接讲解或打印保存为 PDF。标记为待运行的字段要在明天完成实际运行后更新，不能用旧值冒充新结果。
