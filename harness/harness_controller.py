import argparse
import json
import subprocess
import sys
from pathlib import Path


HARNESS_DIR = Path(__file__).resolve().parent
PROJECT_DIR = HARNESS_DIR.parent

ACTION_FILE = HARNESS_DIR / "llm_action.json"

CIRCUIT_DIR = PROJECT_DIR / "circuit-interface"
PARAMETERS_FILE = CIRCUIT_DIR / "parameters.json"
RUN_ONCE_SCRIPT = CIRCUIT_DIR / "run_once.py"
NETLIST_FILE = CIRCUIT_DIR / "netlist" / "input.scs"
METRICS_FILE = CIRCUIT_DIR / "metrics.json"
MANIFEST_FILE = CIRCUIT_DIR / "run_manifest.json"


def load_json(path):
    with open(path, "r", encoding="utf-8") as f:
        return json.load(f)


def write_json(path, data):
    with open(path, "w", encoding="utf-8") as f:
        json.dump(data, f, indent=2, ensure_ascii=False)
        f.write("\n")


def validate_parameters(action_data):
    if "parameters" not in action_data:
        raise ValueError("optimize action 缺少必需字段: parameters")

    parameters = action_data["parameters"]
    required_parameters = ["Ib", "Cc", "Rz"]

    for name in required_parameters:
        if name not in parameters:
            raise ValueError(f"parameters 缺少必需字段: {name}")

    return parameters


def preflight_check():
    checks = {
        "parameters.json": PARAMETERS_FILE.exists(),
        "run_once.py": RUN_ONCE_SCRIPT.exists(),
        "netlist/input.scs": NETLIST_FILE.exists(),
    }

    print("[Harness] preflight check")

    for name, ok in checks.items():
        status = "OK" if ok else "MISSING"
        print(f"  {name}: {status}")

    return all(checks.values())


def run_once():
    print("[Harness] calling circuit-interface/run_once.py")

    result = subprocess.run(
        [sys.executable, str(RUN_ONCE_SCRIPT)],
        cwd=CIRCUIT_DIR,
    )

    if result.returncode != 0:
        raise RuntimeError(
            f"run_once.py 执行失败，return code = {result.returncode}"
        )

    print("[Harness] run_once.py completed")


def read_results():
    if not METRICS_FILE.exists():
        raise FileNotFoundError(f"缺少结果文件: {METRICS_FILE}")

    if not MANIFEST_FILE.exists():
        raise FileNotFoundError(f"缺少结果文件: {MANIFEST_FILE}")

    metrics = load_json(METRICS_FILE)
    manifest = load_json(MANIFEST_FILE)

    print("[Harness] metrics loaded")
    print(json.dumps(metrics, indent=2, ensure_ascii=False))
    print("[Harness] run status =", manifest.get("status"))


def main():
    parser = argparse.ArgumentParser()

    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="只测试 Harness 调度，不修改真实参数，也不运行 Spectre",
    )

    parser.add_argument(
        "--preflight",
        action="store_true",
        help="检查真实运行 Harness 所需的文件是否存在",
    )

    parser.add_argument(
        "--mock-result",
        action="store_true",
        help="不运行 Spectre，直接读取已有 metrics.json 和 run_manifest.json",
    )

    args = parser.parse_args()

    if args.preflight:
        ok = preflight_check()

        if ok:
            print("[Harness] environment ready")
        else:
            print("[Harness] environment not ready")

        return

    action_data = load_json(ACTION_FILE)

    if "action" not in action_data:
        raise ValueError("llm_action.json 缺少必需字段: action")

    action = action_data["action"]

    if action == "optimize":
        print("[Harness] action = optimize")

        parameters = validate_parameters(action_data)
        print("[Harness] parameters =", parameters)

        if args.dry_run:
            print("[Harness] dry-run mode")
            print("[Harness] would write parameters to:")
            print(f"  {PARAMETERS_FILE}")
            print("[Harness] would call:")
            print(f"  {RUN_ONCE_SCRIPT}")
            print("[Harness] no files changed")
            return

        if args.mock_result:
            print("[Harness] mock-result mode")
            print("[Harness] skip run_once.py")
            read_results()
            return

        if not preflight_check():
            raise RuntimeError("Harness 运行环境检查失败")

        write_json(PARAMETERS_FILE, parameters)
        print(f"[Harness] parameters written to: {PARAMETERS_FILE}")

        run_once()
        read_results()

    elif action == "stop":
        print("[Harness] action = stop")

    else:
        raise ValueError(f"非法 action: {action}")


if __name__ == "__main__":
    main()
