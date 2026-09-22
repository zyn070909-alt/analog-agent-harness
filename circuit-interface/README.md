# Circuit Interface

用于模拟电路自动设计项目中的电路参数写入、Spectre 仿真调用、结果提取与单次评估封装。

当前 TC2_stage 已完成稳定的单次自动评估接口：

```text
parameters.json
→ run_once.py
    ├── update_params.py
    │   └── netlist/input.scs
    ├── run_simulation.py
    │   └── Spectre → psf_python/
    └── extract_metrics.py
        └── metrics.json
→ run_manifest.jsonB# Scripts

用于模拟电路自动设计项目中的仿真控制、结果提取、参数扫描与后续 Harness 自动化。

当前 TC2_stage 已完成单次自动评估闭环：

```text
parameters.json
→ run_once.py
    ├── update_params.py
    │   └── netlist/input.scs
    ├── run_simulation.py
    │   └── Spectre → psf_python/
    └── extract_metrics.py
        └── metrics.json
→ run_manifest.json
