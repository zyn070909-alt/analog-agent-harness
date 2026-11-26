# 11 月 27 日实验室操作步骤

实验室在 Windows 上打开现有 Linux 虚拟机；以下命令全部在虚拟机的仓库根目录执行。运行目录、配置、密钥、网表和 PSF 均留在仓库之外。保留原人工直跑材料，不原地修改。

## 1 固定版本并检查环境

联网时，在干净工作区切换到交付记录中的完整提交号；离线时，解压交付源码 ZIP，核对其中 SOURCE_COMMIT 与交付记录一致。离线源码无需重新初始化 Git，下面两条 Git 命令仅用于 Git 工作区。先运行本机检查工具；出现失败先解决，不开始正式仿真。

```bash
git status --short
git rev-parse HEAD
python3 tools/stage_delivery/verify_local.py --output /absolute/private/path/local-verification.json
command -v srun
command -v psf
```

Spectre 和模型必须在实际计算节点可用。先用实验室已有调度配置执行一次 `srun which spectre`，确认节点的模型访问权限、许可证和共享目录权限。前端机器找不到 Spectre 不足以证明计算节点不可用。

## 2 填写一次路径

将 `tools/stage_delivery/lab_paths.example.json` 复制到仓库外，填入六项配置和输出目录。所有路径均为虚拟机上的绝对路径；`output_dir` 必须是尚不存在的新目录。

| 字段 | 填写内容 |
|---|---|
| output_dir | 本轮私有运行目录；不得位于仓库内 |
| llm_config | 现有真实 AI 配置，使用 api_key_env 或 api_key_file |
| tc2_lab_config | 已通过运行的 TC2 实验室配置 |
| tc2_baseline | 独立人工直跑基准，沿用已审核文件 |
| miller_lab_config | Miller 固定网表配置，含 template_root、netlist_filename、netlist_sha256 |
| cs_lab_config | 共源级固定网表配置，含 netlist_path、netlist_sha256、slurm_node |

Miller 原审核网表哈希：`7b80d3c95a6c55a69587f866e6b0bedcda48842217c85227d67ce383db2e4b54`。
共源级本次已审核输入哈希：`e7b80e566e872546a1edcae70f8aa726830eff38a440f01d534941cee729f900`。
如原始文件与上述值不同，先核对来源和变更，不能为通过检查直接替换哈希。
共源级固定设计点：声明 W0=W1=2 µm，L0=L1=1 µm，Vin=0.9 V，VDD=3.3 V，CL=4 pF，AC 幅度 1 V；温度、模型与扫频沿用审核材料。

```bash
python3 tools/stage_delivery/prepare_lab.py --config /absolute/private/path/lab_paths.json
```

该命令仅生成案例配置、输入哈希记录和 `RUNBOOK.md`，不调用 AI，不提交仿真，也不生成确认文件。三个案例默认都使用真实 AI。仅处理一个案例时可增加 `--cases tc2_stage`、`--cases miller_4_3_2` 或 `--cases diode_load_cs_4_3_1`，但仍需使用全新的 output_dir。

## 3 按生成的 RUNBOOK 执行

优先顺序为 TC2、Miller、共源级。每个案例先 start，人工审核后 continue，最后 status。start 返回 2 且生成确认模板表示正常等待人工确认；API 错误、无候选规格等情况不能当成正常暂停。

人工确认保留候选哈希，填写审核人、时间和来源。论文未提供的单点值来自已审核实验室材料，必须如实标明来源；不得称为 AI 从论文直接抽取。不要机械地全选 accept。共源级回读应覆盖尺寸、偏置、供电、负载和激励；不一致时停止。

本次正常演示每案例预算：提取调用最多 1 次、仿真最多 1 次、修复 0 次。失败后保留失败任务，修复原因后使用新目录，不原地覆盖证据。

## 4 对照实验

PR #8 已提交六任务历史结果。若时间允许，在统一版本上重新执行：

```bash
python3 tools/paper_repro/closed_loop_eval.py prepare --runs-dir /absolute/private/path/new-paired-eval --lab-config /absolute/private/path/tc2_lab_config.json --baseline /absolute/private/path/tc2_baseline.json --llm-config /absolute/private/path/llm_config.json
python3 tools/paper_repro/closed_loop_eval.py run --runs-dir /absolute/private/path/new-paired-eval
python3 tools/paper_repro/closed_loop_eval.py report --runs-dir /absolute/private/path/new-paired-eval --export-dir /absolute/private/path/new-paired-eval-sanitized
```

预算由实验工具固定为每任务 1 次诊断、1 次修复、1 次仿真、最多 3 次 LLM 调用。故障为 Cc 单位错误和模型路径错误；模型路径只从实验室允许列表恢复。

这套实验使用脚本填入冻结设置的 setup confirmation，属于受控实验，不等同于现场人工逐项确认。报告中保留这一口径。历史六任务可用作阶段证据；若没有新跑，报告明确写“11 月 26 日归档结果，整合版本尚未重跑”，不能写成明天的新结果。

## 5 保存并交付

每个正式任务保留：完整代码 SHA、input_manifest、task_record、calls.jsonl、confirmation、build manifest/check、参数回读（适用时）、run_result、comparison、final_report；在私有目录另存 Spectre 日志和 PSF。

共源级比较项为 1 Hz gain_db，绝对容差 0.0001 dB，不要求 PM。TC2 和 Miller 使用各自基准的五项指标，不互换测量定义或基准。各案例 comparison 应全部 PASS；失败如实登记。

共享交付只包含经现有 `export_sanitized_evidence` 脱敏后的任务摘要、比较记录、必要的成功日志摘录和文件哈希。共源级可调用该模块的 export_task 导出单案例；不得把原始工作目录直接压缩上传。API、模型和许可证错误属于环境阻断，记录原因及耗时，不能计为电路性能失败或成功。
