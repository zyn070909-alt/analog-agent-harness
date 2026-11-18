"""Interactive one-call smoke test. The API key stays in process memory."""

import getpass
import os
import subprocess
import sys
from pathlib import Path


HERE = Path(__file__).resolve().parent


def main():
    key = os.environ.get("DEEPSEEK_API_KEY")
    if not key:
        try:
            key = getpass.getpass("DeepSeek API key（输入时不显示）: ")
        except (EOFError, KeyboardInterrupt):
            print("\n已取消，未调用 API。", file=sys.stderr)
            return 1
    if not key.strip():
        print("API key 为空，未调用 API。", file=sys.stderr)
        return 1
    env = os.environ.copy()
    env["DEEPSEEK_API_KEY"] = key.strip()
    command = [sys.executable, str(HERE / "llm_adapter.py"),
               "--input", str(HERE / "harness_input.json"),
               "--output", str(HERE / "llm_action.json")]
    result = subprocess.run(command, cwd=HERE, env=env)
    if result.returncode == 0:
        print("真实 AI 调用成功；请检查 harness/llm_action.json。")
    return result.returncode


if __name__ == "__main__":
    raise SystemExit(main())
