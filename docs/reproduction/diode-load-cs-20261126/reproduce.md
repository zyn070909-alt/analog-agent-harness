# 固定设计点复跑

在实验室虚拟机的仓库根目录执行。使用作者的
`EDA_OP_test/CS_diodeload` 导出网表副本。保留模型引用顺序和
仿真选项，关闭原 noise 分析，加入以下两行。输入源 V1 已有 `mag=1`。

```spectre
ac ac start=1 stop=1G dec=10
save net2 net1
```

设置三个变量。`CS_NETLIST` 指向已人工核对的 AC 网表，
`CS_SLURM_NODE` 填能够读取网表和写入任务目录的 Slurm 节点名，
`CS_RUN_DIR` 填共享目录下一个尚未创建的绝对路径。

```bash
export CS_NETLIST=/absolute/path/to/reviewed/input.scs
export CS_SLURM_NODE=your-slurm-node
export CS_RUN_DIR=/absolute/path/on/shared-storage/diode-cs-regression

python3 - <<'PY'
import hashlib
import json
import os
from pathlib import Path

repo = Path.cwd()
case_dir = repo / "tools/paper_repro/examples/cases/diode_load_cs_4_3_1"
docs = repo / "docs/reproduction/diode-load-cs-20261126"
run = Path(os.environ["CS_RUN_DIR"]).resolve()
netlist = Path(os.environ["CS_NETLIST"]).resolve(strict=True)
if not netlist.is_file() or not netlist.stat().st_size:
    raise SystemExit("The reviewed netlist must be a nonempty file")

case = json.loads((case_dir / "case.json").read_text(encoding="utf-8"))
case.pop("review_only", None)
case.pop("review_missing", None)
case.update(
    workflow_mode="regression",
    evidence_package=str((case_dir / case["evidence_package"]).resolve()),
    base_spec=str(docs / "fixed_point_spec.example.json"),
    measurement_definition=str(case_dir / "measurement.json"),
    lab_config="lab_config.json",
    baseline=str(docs / "manual_baseline.example.json"),
    template_builder={"path": str(case_dir / "build_diode_cs_template.py")},
)
lab = {
    "netlist_path": str(netlist),
    "netlist_sha256": hashlib.sha256(netlist.read_bytes()).hexdigest(),
    "slurm_node": os.environ["CS_SLURM_NODE"],
}
run.mkdir(parents=True, exist_ok=False)
for name, data in (
    ("case.json", case),
    ("lab_config.json", lab),
    ("fixture.json", {"fields": []}),
):
    (run / name).write_text(
        json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
PY

task="$CS_RUN_DIR/task"
python3 tools/paper_repro/paper_repro.py start \
  --case-config "$CS_RUN_DIR/case.json" \
  --task-dir "$task" \
  --llm-provider fixture \
  --llm-fixture "$CS_RUN_DIR/fixture.json"
```

`start` 返回 `2` 且生成 `review/confirmation.template.json` 表示
等待确认。核对 `review/candidate_spec.json` 和人工检查过的网表。
复制模板为 `review/confirmation.json`，保留候选 SHA256。
填写 `confirmer`、`confirmed_at` 和 `source`。对 `fields` 中每项
使用 `set`，从 `fixed_point_spec.example.json` 取对应字段的值。
尺寸、偏置和测试条件同时填写单位。模型名称和 corner 填字符串。
为 `groups` 中的决定填写来源，`baseline_suitability` 使用
模板中的 `regression_mode`。

```bash
python3 tools/paper_repro/paper_repro.py continue \
  --task-dir "$task" \
  --confirmation "$task/review/confirmation.json"

python3 tools/paper_repro/paper_repro.py status --task-dir "$task"
grep -F 'gain_db' "$task/report/final_report.md"
```

验收检查 `completed`、`measurement=success`、`comparison=success`
和增益行的 `PASS`。人工基准为 5.031109796210523 dB，绝对容差为
0.0001 dB。设计适用性仍由独立审核确认。网表、实验室配置、
Spectre 日志和原始 PSF 保存在实验室环境中。
