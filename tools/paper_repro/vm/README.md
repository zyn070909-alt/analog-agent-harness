# 虚拟机部署说明

## 一、根据前两次交付确定的目录

2026-11-21 交付使用仓库内相对路径：

```text
tools/repro/...
circuit-interface/run_once.py
```

2026-11-23 交付中出现过的实验室路径：

```text
/home/DataTransfer/RFRL39_AgentHarness/
/home/DataTransfer/RFRL39_YeLiu/tc2-integration.jlAKux
/home/DataTransfer/RFRL39_YeLiu/tc2-evidence-1123.mcnq8q1z.zip
```

因此本包建议部署为：

```text
/home/DataTransfer/RFRL39_AgentHarness/
├── analog-agent-harness/          # Git clone 或解压后的源码
├── paper_repro_runs/              # 每次任务独立目录，不进 Git
└── restricted/
    ├── lab_config.json            # 实验室模型路径配置，不进 Git
    ├── metrics_baseline.json      # 人工基准，按组内规则管理
    └── tc2-template/              # 受限模板、网表和参数映射
```

叶柳现有目录只读保留：

```text
/home/DataTransfer/RFRL39_YeLiu/
```

不要直接修改叶柳原目录；真实适配器应将模板复制到新 task 目录后再写参数。

## 二、配置路径

复制：

```bash
cd /home/DataTransfer/RFRL39_AgentHarness/analog-agent-harness/tools/paper_repro/vm
cp vm_paths.example.env vm_paths.env
```

修改 `vm_paths.env`：

- `REPO_ROOT`
- `RUNS_DIR`
- `RESTRICTED_DIR`
- `BASELINE`
- `LAB_CONFIG`
- `BUILDER`
- `LLM_PROVIDER`
- `LLM_CONFIG`

`vm_paths.env` 只保存在虚拟机，不提交 Git。

## 三、检查环境

```bash
bash tools/paper_repro/vm/check_paths.sh
bash tools/paper_repro/vm/run_tests.sh
```

## 四、当前可用适配器

当前 VM 包包含：

```text
tools/paper_repro/examples/fallback_template_builder.py
```

它使用 `lab_config.json` 中的 `template_root`，把现有 `dense_integration_1123` 复制到新任务目录，清除旧 metrics、manifest、PSF 和日志，再写入确认规格。

该适配器要求模板至少包含：

```text
run_once.py
update_params.py
run_simulation.py
extract_metrics.py
netlist/input.scs
```

## 五、离线验证

使用 fixture，不调用真实 API：

```bash
cd /home/DataTransfer/RFRL39_AgentHarness/analog-agent-harness
export PAPER_REPRO_VM_CONFIG="$PWD/tools/paper_repro/vm/vm_paths.env"
```

在 `vm_paths.env` 中临时设置：

```text
LLM_PROVIDER=fixture
```

然后运行：

```bash
bash tools/paper_repro/vm/run_extract.sh /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/offline-smoke
```

## 六、真实 LLM 抽取

在 `vm_paths.env` 中设置：

```text
LLM_PROVIDER=openai
LLM_CONFIG=/home/DataTransfer/RFRL39_AgentHarness/restricted/llm_config.json
```

`llm_config.json` 示例：

```json
{
  "endpoint": "https://example.com/v1/chat/completions",
  "model": "model-name",
  "api_key_env": "MODEL_API_KEY",
  "timeout_s": 600
}
```

API key 只放在虚拟机环境变量中。

## 七、人工确认后继续

```bash
bash tools/paper_repro/vm/run_continue.sh \
  /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/<task-id> \
  /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/<task-id>/review/confirmation.json
```

正式继续运行前必须存在：

- `BUILDER`
- `LAB_CONFIG`
- `BASELINE`
- 真实人工确认文件

## 八、Git 与敏感文件边界

进入 Git：

- 源码、测试、接口文档
- 脱敏证据包
- 脱敏报告和哈希
- VM 启动脚本模板

不进入 Git：

- 真实模型和网表
- 完整日志和 PSF
- `vm_paths.env`
- `lab_config.json`
- `llm_config.json`
- API key
- `paper_repro_runs/`