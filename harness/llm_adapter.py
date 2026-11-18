"""Turn a state snapshot into a validated optimize/stop JSON action."""

import argparse
import json
import os
import sys
import urllib.error
import urllib.request
from pathlib import Path

from harness_common import read_json, validate_action, write_json


HERE = Path(__file__).resolve().parent


def build_prompt(data, template):
    if not isinstance(data, dict):
        raise ValueError("harness_input.json 必须是对象")
    required = ("current_parameters", "current_metrics", "targets", "constraints", "history_summary")
    missing = [key for key in required if key not in data]
    if missing:
        raise ValueError(f"harness_input.json 缺少字段: {', '.join(missing)}")
    return template + "\n\n当前状态 JSON:\n" + json.dumps(data, ensure_ascii=False, indent=2)


def call_llm(prompt, config, round_index):
    provider = config.get("provider")
    if provider == "mock_sequence":
        responses = config.get("responses", [])
        if round_index < 1 or round_index > len(responses):
            raise ValueError(f"mock_sequence 缺少第 {round_index} 轮回复")
        response = responses[round_index - 1]
        return response if isinstance(response, str) else json.dumps(response, ensure_ascii=False)
    if provider != "openai_compatible":
        raise ValueError(f"不支持的 LLM provider: {provider!r}")
    key_name = config.get("api_key_env")
    if not isinstance(key_name, str) or not os.environ.get(key_name):
        raise RuntimeError(f"缺少 API key 环境变量: {key_name}")
    endpoint = config.get("endpoint")
    model = config.get("model")
    if not isinstance(endpoint, str) or not endpoint.startswith("https://") or not model:
        raise ValueError("需要 HTTPS endpoint 和 model")
    payload = {"model": model, "messages": [{"role": "user", "content": prompt}], "temperature": 0}
    for option in ("response_format", "max_tokens", "thinking"):
        if option in config:
            payload[option] = config[option]
    request = urllib.request.Request(
        endpoint,
        data=json.dumps(payload).encode("utf-8"),
        headers={"Authorization": f"Bearer {os.environ[key_name]}", "Content-Type": "application/json"},
        method="POST",
    )
    timeout = config.get("timeout_s", 30)
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            body = json.loads(response.read().decode("utf-8"))
    except urllib.error.HTTPError as exc:
        raise RuntimeError(f"LLM API HTTP {exc.code}") from exc
    except (urllib.error.URLError, TimeoutError) as exc:
        raise RuntimeError(f"LLM API 超时或网络错误: {exc}") from exc
    try:
        content = body["choices"][0]["message"]["content"]
    except (KeyError, IndexError, TypeError) as exc:
        raise ValueError("LLM API 返回缺少 message.content") from exc
    if not isinstance(content, str) or not content.strip():
        raise ValueError("LLM API 返回为空")
    return content


def extract_json(raw):
    if not isinstance(raw, str) or not raw.strip():
        raise ValueError("LLM 返回为空")
    text = raw.strip()
    if text.startswith("```json") and text.endswith("```"):
        text = text[7:-3].strip()
    elif text.startswith("```") and text.endswith("```"):
        text = text[3:-3].strip()
    try:
        return json.loads(text)
    except json.JSONDecodeError as exc:
        raise ValueError(f"LLM 返回不是合法 JSON: {exc}") from exc


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--input", type=Path, default=HERE / "harness_input.json")
    parser.add_argument("--output", type=Path, default=HERE / "llm_action.json")
    default_config = HERE / "llm_config.json"
    if not default_config.exists():
        default_config = HERE / "llm_config.example.json"
    parser.add_argument("--config", type=Path, default=default_config)
    parser.add_argument("--prompt", type=Path, default=HERE / "prompt_template.md")
    parser.add_argument("--round-index", type=int, default=1)
    parser.add_argument("--response-file", type=Path, help="仅用于离线测试，读取原始 LLM 回复")
    args = parser.parse_args()
    try:
        data = read_json(args.input)
        prompt = build_prompt(data, args.prompt.read_text(encoding="utf-8"))
        if args.response_file:
            raw = args.response_file.read_text(encoding="utf-8")
        else:
            raw = call_llm(prompt, read_json(args.config), args.round_index)
        action = validate_action(extract_json(raw))
        write_json(args.output, action)
        print(f"action={action['action']} written to {args.output}")
        return 0
    except Exception as exc:
        args.output.unlink(missing_ok=True)
        print(f"llm_adapter error: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
