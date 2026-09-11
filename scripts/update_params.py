#!/usr/bin/env python3
import argparse
import difflib
import json
import re
import shutil
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parent
PARAM_FILE = BASE_DIR / "parameters.json"
NETLIST_FILE = BASE_DIR / "netlist" / "input.scs"
BACKUP_FILE = BASE_DIR / "netlist" / "input.scs.bak"
DIFF_FILE = BASE_DIR / "diff.txt"
COMPARE_FILE = BASE_DIR / "修改前后对照.md"

TARGETS = ("Ib", "Cc", "Rz")


def load_params(path: Path):
    data = json.loads(path.read_text(encoding="utf-8"))
    missing = [k for k in TARGETS if k not in data]
    if missing:
        raise KeyError(f"parameters.json 缺少字段: {missing}")
    return {k: str(data[k]) for k in TARGETS}


def replace_parameter_once(text: str, name: str, new_value: str):
    lines = text.splitlines(keepends=True)
    matches = []

    for idx, line in enumerate(lines):
        stripped = line.lstrip()
        if stripped.startswith("//") or stripped.startswith("*"):
            continue

        pattern = rf'(?<![\w])({re.escape(name)})\s*=\s*([^\s\\]+)'
        for m in re.finditer(pattern, line):
            matches.append((idx, m))

    if len(matches) != 1:
        raise RuntimeError(f"{name} 应唯一匹配 1 次，实际匹配 {len(matches)} 次")

    idx, m = matches[0]
    old_value = m.group(2)
    line = lines[idx]
    start, end = m.span(2)
    lines[idx] = line[:start] + new_value + line[end:]
    return "".join(lines), old_value, idx + 1


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--dry-run", action="store_true", help="只预览，不写文件")
    args = parser.parse_args()

    if not PARAM_FILE.exists():
        raise FileNotFoundError(PARAM_FILE)
    if not NETLIST_FILE.exists():
        raise FileNotFoundError(NETLIST_FILE)

    params = load_params(PARAM_FILE)
    before = NETLIST_FILE.read_text(encoding="utf-8")
    after = before
    changes = {}

    for name in TARGETS:
        after, old_value, line_no = replace_parameter_once(after, name, params[name])
        changes[name] = {
            "old": old_value,
            "new": params[name],
            "line": line_no,
        }

    diff = "".join(difflib.unified_diff(
        before.splitlines(keepends=True),
        after.splitlines(keepends=True),
        fromfile="before/input.scs",
        tofile="after/input.scs",
    ))

    print("=" * 64)
    print("参数写入脚本 update_params.py")
    print("=" * 64)
    print(f"参数文件 : {PARAM_FILE}")
    print(f"目标网表 : {NETLIST_FILE}")
    print(f"运行模式 : {'预览（不写文件）' if args.dry_run else '实际写入'}")
    print("-" * 64)
    print("参数    修改前         修改后         行号")
    print("-" * 64)
    for name in TARGETS:
        c = changes[name]
        print(f"{name:<6}{c['old']:<15}{c['new']:<15}{c['line']}")
    print("-" * 64)
    print(diff if diff else "[无变化]")

    if args.dry_run:
        print("[预览结束] 未写入网表。")
        return

    if not BACKUP_FILE.exists():
        shutil.copy2(NETLIST_FILE, BACKUP_FILE)

    NETLIST_FILE.write_text(after, encoding="utf-8")
    written = NETLIST_FILE.read_text(encoding="utf-8")
    if written != after:
        raise RuntimeError("写入后自检失败")

    DIFF_FILE.write_text(diff, encoding="utf-8")

    lines = ["# 参数修改前后对照", ""]
    for name in TARGETS:
        c = changes[name]
        lines += [
            f"## {name}",
            "",
            f"- 修改前：`{c['old']}`",
            f"- 修改后：`{c['new']}`",
            f"- 行号：{c['line']}",
            "",
        ]
    COMPARE_FILE.write_text("\n".join(lines), encoding="utf-8")

    print("[自检] 三个参数均已正确写入。")
    print(f"[成功] 网表已更新：{NETLIST_FILE}")
    print(f"      diff：{DIFF_FILE}")
    print(f"      对照：{COMPARE_FILE}")
    print(f"      备份：{BACKUP_FILE}")


if __name__ == "__main__":
    main()
