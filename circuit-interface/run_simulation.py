#!/usr/bin/env python3
import subprocess
import sys
from datetime import datetime
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parent
NETLIST_DIR = BASE_DIR / "netlist"
INPUT_SCS = NETLIST_DIR / "input.scs"
PSF_DIR = BASE_DIR / "psf_python"
RUN_LOG = BASE_DIR / "simulation_run.log"

SPECTRE_CMD = [
    "srun",
    "--cpus-per-task=3",
    "--mem=3GB",
    "spectre",
    "-64",
    "input.scs",
    "+escchars",
    "+log",
    str(PSF_DIR / "spectre.out"),
    "-format",
    "psfxl",
    "-raw",
    str(PSF_DIR),
]


def main():
    if not INPUT_SCS.exists():
        print(f"[错误] 找不到网表：{INPUT_SCS}")
        sys.exit(1)

    PSF_DIR.mkdir(parents=True, exist_ok=True)

    start = datetime.now()
    print("=" * 60)
    print(f"开始时间：{start}")
    print(f"工作目录：{NETLIST_DIR}")
    print(f"输入网表：{INPUT_SCS}")
    print(f"结果目录：{PSF_DIR}")
    print("=" * 60)

    with RUN_LOG.open("w", encoding="utf-8") as logf:
        proc = subprocess.Popen(
            SPECTRE_CMD,
            cwd=NETLIST_DIR,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            bufsize=1,
        )

        full_output = []
        for line in proc.stdout:
            print(line, end="")
            logf.write(line)
            full_output.append(line)

        proc.wait()

    output_text = "".join(full_output)
    success_by_text = "spectre completes with 0 errors" in output_text.lower()
    success = proc.returncode == 0 and success_by_text

    end = datetime.now()
    print("=" * 60)
    print(f"结束时间：{end}")
    print(f"进程返回码：{proc.returncode}")
    print(f"最终结果：{'仿真成功' if success else '仿真失败'}")
    print(f"PSF路径：{PSF_DIR}")
    print(f"日志路径：{PSF_DIR / 'spectre.out'}")
    print(f"运行记录：{RUN_LOG}")

    if not success:
        sys.exit(1)


if __name__ == "__main__":
    main()
