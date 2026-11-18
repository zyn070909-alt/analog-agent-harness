"""Shared JSON contract for the harness layer."""

import json
import math
import os
import re
import tempfile
from datetime import datetime, timezone
from pathlib import Path


VARIABLES = ("Ib", "Cc", "Rz")
METRICS = ("gain_db_1hz", "ugf_hz", "phase_at_ugf_deg", "pm_deg", "irn_10hz_v_sqrt_hz")
SCALES = {"": 1.0, "p": 1e-12, "n": 1e-9, "u": 1e-6, "m": 1e-3, "k": 1e3, "meg": 1e6}


def now():
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def read_json(path):
    with Path(path).open(encoding="utf-8") as stream:
        return json.load(stream)


def write_json(path, value):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, temporary = tempfile.mkstemp(prefix=f".{path.name}.", dir=path.parent)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as stream:
            json.dump(value, stream, ensure_ascii=False, indent=2, allow_nan=False)
            stream.write("\n")
        os.replace(temporary, path)
    finally:
        if os.path.exists(temporary):
            os.unlink(temporary)


def parse_value(value):
    if isinstance(value, bool):
        raise ValueError("布尔值不是设计参数")
    if isinstance(value, (int, float)):
        number = float(value)
    else:
        match = re.fullmatch(r"\s*([+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?)\s*(meg|[pnumk]?)\s*", str(value), re.I)
        if not match:
            raise ValueError(f"无法解析设计参数: {value!r}")
        number = float(match.group(1)) * SCALES[match.group(2).lower()]
    if not math.isfinite(number) or number <= 0:
        raise ValueError(f"设计参数必须为有限正数: {value!r}")
    return number


def validate_action(action):
    if not isinstance(action, dict):
        raise ValueError("LLM action 必须是 JSON 对象")
    kind = action.get("action")
    if kind not in ("optimize", "stop"):
        raise ValueError(f"非法 action: {kind!r}; 只允许 optimize 或 stop")
    allowed = {"action", "reason", "parameters"} if kind == "optimize" else {"action", "reason"}
    if set(action) - allowed:
        raise ValueError(f"action 包含未知字段: {sorted(set(action) - allowed)}")
    if "reason" in action and not isinstance(action["reason"], str):
        raise ValueError("reason 必须是字符串")
    if kind == "optimize":
        params = action.get("parameters")
        if not isinstance(params, dict):
            raise ValueError("optimize 缺少 parameters 对象")
        if set(params) != set(VARIABLES):
            raise ValueError(f"parameters 必须且只能包含 {', '.join(VARIABLES)}")
        for name in VARIABLES:
            parse_value(params[name])
    elif "parameters" in action:
        raise ValueError("stop 不允许包含 parameters")
    return action


def validate_result(metrics, manifest, start_epoch):
    if not isinstance(manifest, dict) or manifest.get("status") != "success":
        raise ValueError("run_manifest.json 未标记 success")
    if not isinstance(metrics, dict) or not isinstance(metrics.get("metrics"), dict):
        raise ValueError("metrics.json 缺少 metrics 对象")
    if not isinstance(metrics.get("design_variables"), dict):
        raise ValueError("metrics.json 缺少 design_variables 对象")
    for name in METRICS:
        value = metrics["metrics"].get(name)
        if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
            raise ValueError(f"无效指标 {name}: {value!r}")
    for name in VARIABLES:
        value = metrics["design_variables"].get(name)
        if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
            raise ValueError(f"无效仿真参数 {name}: {value!r}")
    if manifest.get("result_freshness", {}).get("status") != "success":
        raise ValueError("run_manifest.json 未通过结果时效性检查")
    if manifest.get("parameter_consistency", {}).get("status") != "success":
        raise ValueError("run_manifest.json 未通过参数一致性检查")
    for step_name in ("update_params", "simulation", "extract_metrics"):
        step = manifest.get("steps", {}).get(step_name, {})
        if step.get("status") != "success" or step.get("return_code") != 0:
            raise ValueError(f"run_manifest.json 中 {step_name} 未成功")
    return metrics
