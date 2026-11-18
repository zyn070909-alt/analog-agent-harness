# LLM Adapter v0.1

输入 `harness_input.json` 包含当前参数、当前指标、目标、约束和最近 5 轮历史。`llm_adapter.py` 用 `prompt_template.md` 构建提示，调用配置的 OpenAI 兼容 Chat Completions HTTPS 接口，提取 JSON，并按 `action_schema.json` 对应的规则验证。输出只允许 `optimize` 或 `stop`。

## 配置

```bash
cd harness
cp llm_config.example.json llm_config.json
# 默认使用 DeepSeek Flash；仅在需要更换模型时修改配置
export DEEPSEEK_API_KEY='你的密钥'
python3 llm_adapter.py
```

示例配置已预设 DeepSeek Flash 的 Chat Completions 端点、JSON 输出和非思考模式。`llm_config.json` 已被 `.gitignore` 排除。代码只从 `DEEPSEEK_API_KEY` 环境变量读取密钥；不要将密钥写进示例、测试日志或仓库。

离线验证原始回复时使用 `--response-file`；完整循环测试可将 `examples/mock_llm_config.json` 作为 `--llm-config`，但这只验证接口，不代表真实 LLM 调用。解析器接受纯 JSON 和单独的 Markdown JSON 代码块；拒绝解释文字、空返回、字段缺失、非法 action、无效设计参数。超时、HTTP 错误和缺少 API key 会明确报错，且删除旧输出文件。
