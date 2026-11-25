# Miller 4.3.2 导出网表回归

案例使用 FBH_2024/TB_2stageOTA_SMC 的原样导出作为固定实验工作点。SHA-256 锁定原始网表，仿真在 Slurm 节点本地目录执行。保留原始器件尺寸、倍率、模型引用和 STB/noise 设置。基准来自首次成功的 Miller 运行，论文图 4-15 的对应关系仍待确认。M10 模型范围和 scale 重复定义警告需随验收保留。

## 在实验室 VM 验证

从仓库根目录运行以下命令。请用独立 worktree 应用补丁。

```bash
share=/home/DataTransfer/RFRL39_YeLiu
sha256sum "$share/FBH_2024__TB_2stageOTA_SMC.scs"
```

哈希应为 `7b80d3c95a6c55a69587f866e6b0bedcda48842217c85227d67ce383db2e4b54`。如不一致，先核对文件来源和换行，保留审核过的网表。

```bash
case_dir=tools/paper_repro/examples/cases/miller_4_3_2
cli=tools/paper_repro/paper_repro.py
runs=/home/DataTransfer/RFRL39_YeLiu/miller-harness-runs
mkdir -p "$runs"
task="$runs/miller-$(date +%Y%m%d-%H%M%S)"
python3 "$cli" start --case-config "$case_dir/case.json" \
  --runs-dir "$runs" --task-dir "$task" --llm-provider openai \
  --llm-config /home/DataTransfer/RFRL39_AgentHarness/restricted/llm_config.json
python3 "$cli" status --task-dir "$task"
```

看到 `needs_review` 后，对照案例目录内的 `base_spec.json` 和原网表审核 `$task/review/candidate_spec.json`。复制同一目录内的 `confirmation.template.json` 为 `confirmation.json`，保留候选哈希，填写审核人、确认时间和来源。与网表一致且有证据的字段可保留 accept，缺失或错误的字段按实际值填 set、value、unit 和来源。六个组的决策和来源也要填写，基准适用性保留 regression_mode。

```bash
python3 "$cli" continue --task-dir "$task" \
  --confirmation "$task/review/confirmation.json" --run-timeout-s 3600
python3 "$cli" status --task-dir "$task"
cat "$task/output/comparison.json"
```

五项比较需要全部 PASS。案例的绝对容差沿用首轮手动结果的对照容差，属于初版回归设置。如果新运行超差，先核对运行日志、模型和实测值，再讨论跨次仿真容差。网表和 PSF 留在实验室。
