# LLM Adapter 离线测试记录

运行：`python3 -m unittest discover -s harness/tests -v`。

| 场景 | 预期 | 离线结果 |
|---|---|---|
| 合法 stop | 生成 action | PASS |
| 合法 optimize | 生成含 Ib/Cc/Rz 的 action | PASS |
| 非 JSON 或空返回 | 拒绝且不保留旧输出 | PASS |
| 缺少 parameters | 拒绝 | PASS |
| 非法 action | 拒绝 | PASS |
| stop 附带 parameters | 拒绝 | PASS |
| 缺少 API key | 明确报错 | PASS |
| DeepSeek 请求格式 | 发送模型名、JSON 模式和非思考设置 | PASS（模拟 HTTP 响应） |

这份报告只覆盖本地模拟回复；真实模型 API 超时、HTTP 错误和输出质量仍需在配置真实 provider 后验收。
