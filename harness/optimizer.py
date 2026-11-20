"""Small bounded search that evaluates candidates only through run_once.py JSON."""

import argparse
import math
import random
import shutil
import subprocess
import sys
import time
from pathlib import Path

from harness_common import VARIABLES, now, parse_value, read_json, validate_action, validate_result, write_json


HERE = Path(__file__).resolve().parent
DEFAULT_CIRCUIT = HERE.parent / "circuit-interface"


def candidate_sequence(seed, bounds, count, rng):
    yield seed
    for _ in range(count - 1):
        candidate = {}
        for name in VARIABLES:
            lo, hi = bounds[name]
            value = rng.uniform(lo, hi)
            suffix = "u" if name == "Ib" else "p" if name == "Cc" else ""
            scale = 1e-6 if suffix == "u" else 1e-12 if suffix == "p" else 1
            candidate[name] = f"{value / scale:.6g}{suffix}"
        yield candidate


def run_candidate(parameters, circuit_dir, trial_dir, timeout):
    trial_dir.mkdir(parents=True, exist_ok=True)
    write_json(trial_dir / "parameters.json", parameters)
    write_json(circuit_dir / "parameters.json", parameters)
    metrics_path = circuit_dir / "metrics.json"
    manifest_path = circuit_dir / "run_manifest.json"
    for path in (metrics_path, manifest_path):
        path.unlink(missing_ok=True)
    started_at = now()
    started_epoch = time.time()
    try:
        process = subprocess.run(
            [sys.executable, str(circuit_dir / "run_once.py")],
            cwd=circuit_dir, capture_output=True, text=True, timeout=timeout,
        )
        output = process.stdout + process.stderr
        return_code = process.returncode
    except subprocess.TimeoutExpired as exc:
        output = f"run_once.py timeout after {timeout}s: {exc}"
        return_code = 124
    (trial_dir / "run_once.log").write_text(output, encoding="utf-8")
    record = {"started_at": started_at, "finished_at": now(), "return_code": return_code,
              "command": [sys.executable, str(circuit_dir / "run_once.py")], "parameters": parameters}
    write_json(trial_dir / "run_invocation.json", record)
    if manifest_path.exists():
        record["manifest"] = read_json(manifest_path)
        write_json(trial_dir / "run_manifest.json", record["manifest"])
    if return_code != 0:
        raise RuntimeError(f"run_once.py 失败，返回码 {return_code}")
    if not metrics_path.exists() or not manifest_path.exists():
        raise RuntimeError("run_once.py 未生成新的 metrics.json 和 run_manifest.json")
    if min(metrics_path.stat().st_mtime, manifest_path.stat().st_mtime) < started_epoch - 1:
        raise RuntimeError("结果文件早于本次运行")
    metrics = read_json(metrics_path)
    manifest = read_json(manifest_path)
    validate_result(metrics, manifest, started_epoch)
    for name in VARIABLES:
        if not math.isclose(parse_value(parameters[name]), metrics["design_variables"][name], rel_tol=1e-6, abs_tol=1e-18):
            raise RuntimeError(f"仿真使用的 {name} 与请求参数不一致")
    write_json(trial_dir / "metrics.json", metrics)
    snapshot_trial_outputs(circuit_dir, trial_dir)
    return metrics, manifest, record


def snapshot_trial_outputs(circuit_dir, trial_dir):
    netlist_dst = trial_dir / "netlist"
    netlist_dst.mkdir(parents=True, exist_ok=True)
    for name in ("input.scs", "input.scs.bak"):
        src = circuit_dir / "netlist" / name
        if src.is_file():
            shutil.copy2(src, netlist_dst / name)

    psf_src = circuit_dir / "psf_python"
    if psf_src.is_dir():
        psf_dst = trial_dir / "psf_python"
        if psf_dst.exists():
            shutil.rmtree(psf_dst)
        shutil.copytree(psf_src, psf_dst)

    for name in ("simulation_run.log", "diff.txt", "修改前后对照.md"):
        src = circuit_dir / name
        if src.is_file():
            shutil.copy2(src, trial_dir / name)


def materialize_selected_candidate(circuit_dir, trial_dir, parameters, metrics, manifest):
    """Restore all candidate-dependent circuit-interface files."""
    write_json(circuit_dir / "parameters.json", parameters)
    write_json(circuit_dir / "metrics.json", metrics)
    write_json(circuit_dir / "run_manifest.json", manifest)

    netlist_dst = circuit_dir / "netlist"
    netlist_dst.mkdir(parents=True, exist_ok=True)
    for name in ("input.scs", "input.scs.bak"):
        src = trial_dir / "netlist" / name
        if src.is_file():
            shutil.copy2(src, netlist_dst / name)

    psf_src = trial_dir / "psf_python"
    if psf_src.is_dir():
        psf_dst = circuit_dir / "psf_python"
        if psf_dst.exists():
            shutil.rmtree(psf_dst)
        shutil.copytree(psf_src, psf_dst)

    for name in ("simulation_run.log", "diff.txt", "修改前后对照.md"):
        src = trial_dir / name
        if src.is_file():
            shutil.copy2(src, circuit_dir / name)

    write_json(trial_dir / "materialized_to_circuit.json", {
        "parameters": parameters,
        "metrics": metrics.get("metrics", {}),
        "manifest_status": manifest.get("status"),
    })



def optimize(action, config, circuit_dir, round_dir):
    validate_action(action)
    if action["action"] != "optimize":
        raise ValueError("optimizer 仅接受 optimize action")
    trials = config["optimizer"]["trials_per_round"]
    if not isinstance(trials, int) or isinstance(trials, bool) or not 1 <= trials <= 100:
        raise ValueError("trials_per_round 必须在 1 到 100 之间")
    timeout = config["optimizer"]["run_timeout_s"]
    bounds = {}
    for name in VARIABLES:
        raw = config["bounds"][name]
        lo, hi = parse_value(raw["min"]), parse_value(raw["max"])
        if lo > hi:
            raise ValueError(f"{name} 范围无效")
        bounds[name] = (lo, hi)
        value = parse_value(action["parameters"][name])
        if not lo <= value <= hi:
            raise ValueError(f"{name} 超出配置范围")
    if not (circuit_dir / "run_once.py").is_file():
        raise FileNotFoundError("缺少 circuit-interface/run_once.py")
    objective = config["objective"]
    direction = objective["direction"]
    if direction not in ("maximize", "minimize"):
        raise ValueError("objective.direction 必须是 maximize 或 minimize")
    metric_name = objective["metric"]
    best = None
    history = []
    trial_failure = False
    seed = config["optimizer"].get("seed")
    round_number = int(round_dir.name.split("_")[-1]) if round_dir.name.startswith("round_") else 0
    rng = random.Random(None if seed is None else seed + round_number)
    for index, parameters in enumerate(candidate_sequence(action["parameters"], bounds, trials, rng), 1):
        trial_dir = round_dir / f"trial_{index:03d}"
        entry = {"trial": index, "parameters": parameters, "status": "failed", "return_code": None}
        try:
            metrics, manifest, record = run_candidate(parameters, circuit_dir, trial_dir, timeout)
            value = metrics["metrics"].get(metric_name)
            if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
                raise ValueError(f"目标指标 {metric_name} 无效")
            constraints_met = True
            for key, limit in config.get("constraints", {}).items():
                if key.endswith("_min"):
                    constraints_met &= metrics["metrics"][key[:-4]] >= limit
                elif key.endswith("_max"):
                    constraints_met &= metrics["metrics"][key[:-4]] <= limit
                else:
                    raise ValueError(f"不支持的约束: {key}")
            entry.update(status="success", return_code=0, metrics=metrics["metrics"], feasible=bool(constraints_met), objective_value=value)
            rank = (bool(constraints_met), value if direction == "maximize" else -value)
            if best is None or rank > best["rank"]:
                best = {"rank": rank, "trial": index, "trial_dir": trial_dir, "parameters": parameters, "metrics": metrics, "manifest": manifest}
        except Exception as exc:
            entry["error"] = str(exc)
            if (trial_dir / "run_invocation.json").exists():
                entry["return_code"] = read_json(trial_dir / "run_invocation.json")["return_code"]
            trial_failure = True
        history.append(entry)
        write_json(trial_dir / "trial.json", entry)
        if trial_failure:
            break
    if trial_failure:
        result = {"status": "failed", "error": "候选评估失败，本轮未更新状态", "trials": history}
    elif best is None:
        result = {"status": "failed", "error": "所有候选评估均失败", "trials": history}
    else:
        materialize_selected_candidate(
            circuit_dir,
            best["trial_dir"],
            best["parameters"],
            best["metrics"],
            best["manifest"],
        )
        result = {"status": "success", "selected_trial": best["trial"], "parameters": best["parameters"], "metrics": best["metrics"], "manifest": best["manifest"], "feasible": best["rank"][0], "trials": history}
    write_json(round_dir / "optimizer_result.json", result)
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--action", type=Path, required=True)
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--round-dir", type=Path, required=True)
    parser.add_argument("--circuit-dir", type=Path, default=DEFAULT_CIRCUIT)
    args = parser.parse_args()
    try:
        result = optimize(read_json(args.action), read_json(args.config), args.circuit_dir.resolve(), args.round_dir.resolve())
        if result["status"] != "success":
            print(result["error"], file=sys.stderr)
            return 1
        print(f"selected trial {result['selected_trial']}")
        return 0
    except Exception as exc:
        print(f"optimizer error: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
