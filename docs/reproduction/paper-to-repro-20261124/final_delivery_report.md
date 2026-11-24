# fjx 最终交付报告

- 日期：2026-11-24
- 交付人：fjx
- 项目：Analog Agent Harness / 论文证据包到复现流程
- 主案例：参考论文第 4.3.3 节、图 4-16、表 4-21/4-22 的套筒式共源共栅二级运放
- 基线分支：`codex/harness-v01`
- 基线提交：`3becf96`
- 功能分支：`feat/paper-to-repro-20261124`
- 主功能提交：`71a10db`
- 修复与证据提交：`02edb48`
- 远端分支 HEAD：`02edb48`
- PR：[#4](https://github.com/zyn070909-alt/analog-agent-harness/pull/4)
- 当前状态：技术联调通过；正式验收 `needs_review`

## 一、交付结论

本次已完成从论文证据包到真实 Spectre 联调的完整流程：

```text
论文证据包
→ 真实 LLM 提取候选规格
→ 规则校验
→ 人工确认文件
→ 独立任务目录
→ 模板适配
→ 真实 Spectre
→ AC/noise 指标提取
→ 基准比较
→ 最终报告
```

当前最强结论：

```text
本地流程集成：PASS
真实 LLM 抽取：PASS
最小模板适配器：PASS
真实 Spectre：PASS
五项指标比较：PASS
设计适用性：needs_review
正式人工验收：needs_review
```

不能宣称：

- 叶柳正式模板构建器已经完成。
- 本次 `LOCAL-TEST-ONLY` 确认已经代表正式人工批准。
- 设计适用性通过。
- M8、M10、scale 和输入幅度容差问题已经解决。

## 二、交付内容

### 1. 统一流程工具

```text
tools/paper_repro/
```

包含：

- 论文证据包校验
- 真实 LLM 结构化抽取
- 字段证据编号和来源检查
- 单位、完整性、冲突校验
- 候选规格生成
- 人工确认文件哈希绑定
- 确认后继续运行
- 独立任务目录
- 模板构建器调用
- 阶段状态、命令、返回码和文件哈希记录
- 最终报告生成

### 2. 模板适配器

```text
tools/paper_repro/examples/fallback_template_builder.py
```

作用：

- 使用现有 `dense_integration_1123` 作为只读模板来源。
- 复制模板到新任务目录。
- 清除旧 `metrics.json`、`run_manifest.json`、PSF 和日志。
- 写入确认后的尺寸、`Ib`、`Cc`、`Rz`、VDD、CL、温度和扫描设置。
- VDD 通过 `V0.dc` 写入。
- CL 通过 `C1.c` 写入。
- 校验模型引用、参数一致性和文件哈希。
- 生成 `build_manifest.json`。

### 3. 文档

```text
docs/reproduction/paper-to-repro-20261124/
├── README.md
├── field_sources.md
├── template_interface.md
├── local_integration_report.md
├── real_integration_report.md
├── real_integration_summary.json
├── real_llm_extraction.json
├── build_consistency.json
├── verification_summary.json
└── pull_request.md
```

## 三、任务要求对照

| 要求 | 状态 | 证据 |
|---|---|---|
| 基于 `codex/harness-v01@3becf96` | 完成 | PR #4 基线 |
| 新建独立分支 | 完成 | `feat/paper-to-repro-20261124` |
| 不修改现有回归参考数据 | 完成 | 未修改 `docs/reproduction/tc2-stage-20261123` |
| 接收论文证据包 | 完成 | `tc2_stage.evidence.json` |
| 调用真实 LLM 抽取 | 完成 | `codex exec` 返回码 0 |
| 关键字段记录值、单位、证据编号和状态 | 完成 | `real_llm_extraction.json` |
| 区分论文直接、推断、人工补充 | 完成 | 13 个字段均有来源类型 |
| 缺项进入 `needs_review` | 完成 | 单测覆盖缺证据场景 |
| 检查单位和冲突 | 完成 | 规则校验及单测 |
| 保存候选规格 | 完成 | `candidate_spec.json` |
| 读取人工确认文件后继续 | 完成 | 哈希绑定确认流程 |
| 报告记录确认人、内容和版本 | 完成 | 最终报告确认章节 |
| 调用模板构建入口 | 完成 | fallback adapter |
| 接现有 runner、测量和比较工具 | 完成 | 真实 Spectre 联调 PASS |
| 每次任务独立工作目录 | 完成 | `real-integration-v2` |
| 保存状态、哈希、命令和返回码 | 完成 | `state.json`、`build_manifest.json` |
| 当前电路只作为回归基准 | 完成 | `workflow_mode=regression` |
| 不自动把设计适用性改为通过 | 完成 | `design_suitability=needs_review` |
| 删除一条必需证据后停止 | 完成 | 12 项测试覆盖 |
| 确认后继续且不复用旧结果 | 完成 | 旧输出清理与测试 |
| 脱敏 runner 完整入口测试 | 完成 | 本地 mock 集成 |
| 与叶柳真实联调一次 | 部分完成 | 使用现有模板 fallback adapter |
| 独立 PR、提交号和命令 | 完成 | PR #4 / `02edb48` |

## 四、真实 LLM 抽取

已实际调用 `codex exec`。

结果：

```text
provider return code: 0
字段数: 13
缺失字段: 0
无效字段: 0
未解决冲突: 0
抽取状态: ok
```

论文直接字段：

- `bias.Ib`
- `test_conditions.vdd_v`
- `test_conditions.load_capacitance_f`

人工补充字段：

- 模型名称和 corner
- 具体器件尺寸
- `bias.Cc`
- `bias.Rz`
- 温度
- 输入幅度

## 五、真实 Spectre 联调

任务：

```text
real-integration-v2
```

执行结果：

```text
template_build: success
simulation: success
measurement: success
comparison: PASS
overall_status: completed
runner return code: 0
real_spectre: true
```

五项指标：

| 指标 | 结果 |
|---|---:|
| 低频平台增益 | 111.58646998099722 dB |
| 3 dB 带宽 | 43.427437437229216 Hz |
| UGF | 13666578.533096895 Hz |
| PM | 44.745805116538946 deg |
| 10 Hz 输入等效噪声 | 1.78929e-6 V/sqrt(Hz) |

基准比较：

| 指标 | 基准 | 新结果 | 绝对误差 | 状态 |
|---|---:|---:|---:|---|
| Gain | 111.5634724442971 dB | 111.58646998099722 dB | 0.0229975367 dB | PASS |
| BW | 43.390505988123834 Hz | 43.427437437229216 Hz | 0.0369314491 Hz | PASS |
| UGF | 13636067.385137005 Hz | 13666578.533096895 Hz | 30511.14796 Hz | PASS |
| PM | 44.69974673585827 deg | 44.745805116538946 deg | 0.0460583807 deg | PASS |
| Noise | 1.78929e-6 V/sqrt(Hz) | 1.78929e-6 V/sqrt(Hz) | 0 | PASS |

脱敏联调证据包：

```text
real_integration_v2_sanitized_20261124.tar.gz
SHA256: 2e1204d637764f165d2cf74fae293bb140d683c21bd15b79a25fe4c24b744a77
```

## 六、测试结果

### 尺寸 SI 写入回归

已发现并修复尺寸单位写入问题：

- 旧行为：`W1=24.8, unit=um` 可能被直接写成 `W1=24.8`。
- 新行为：先统一转换为 SI 值，再写入网表。
- 回归用例：`W1=24.8, unit=um` -> `W1=2.48e-05`。
- `24.8u` 与 `unit=m` 的写法也会得到同等 SI 值。


```text
tools/paper_repro: 15/15 PASS
tools/repro:       17/17 PASS
harness:            9/9 PASS
```

覆盖：

- 删除必需证据进入 `needs_review`
- 伪造证据编号被拒绝
- 确认文件哈希不匹配被拒绝
- 人工确认后继续运行
- 旧结果不重复使用
- runner 无新结果时失败
- 不支持的模板字段被拒绝
- 构建清单哈希不匹配被拒绝
- 回归模式保持 `needs_review`
- 最小模板适配器复制与旧结果清理

## 七、证据附件位置

仓库内可直接查看：

```text
docs/reproduction/paper-to-repro-20261124/evidence/real_llm/
docs/reproduction/paper-to-repro-20261124/evidence/real_integration_v2/
```

真实 LLM 证据包含调用命令、返回码、prompt、原始输出、抽取结果、候选规格和确认规格。

真实联调证据包含 `state.json`、`run_result.json`、`confirmed_spec.json`、`confirmation_report.json`、`build_manifest.json`、最终报告和控制台记录。

证据目录使用两套哈希：

- `SHA256SUMS.txt`：按 Git 中最终脱敏文件（LF 换行）生成，可执行 `sha256sum -c SHA256SUMS.txt`。
- `ORIGINAL_EVIDENCE_HASHES.json`：保存真实 VM 联调包和原始本地 LLM 运行文件的来源哈希，仅用于追溯，不对应 Git 检出后的字节。

## 八、Git 与 PR 状态

```text
分支：feat/paper-to-repro-20261124
基线：3becf96
主功能提交：71a10db
修复与证据提交：02edb48
远端分支 HEAD：02edb48
PR：#4
目标分支：codex/harness-v01
状态：Open
提交数：2
最终变更规模：以 GitHub PR #4 页面为准
```

`tools/repro/repro_cli.py` 最终差异：

```text
13 insertions，8 deletions
```

没有把真实网表、模型、PSF、完整日志或实验室运行目录提交到 Git。

## 九、复现命令

### 1. 启动抽取

```bash
python tools/paper_repro/paper_repro.py extract \
  --evidence tools/paper_repro/examples/tc2_stage.evidence.json \
  --spec-template tools/paper_repro/examples/tc2_stage.base_spec.json \
  --runs-dir tools/paper_repro/runs \
  --llm-provider codex
```

### 2. 人工确认后继续

```bash
python tools/paper_repro/paper_repro.py continue \
  --task-dir tools/paper_repro/runs/<task-id> \
  --confirmation tools/paper_repro/runs/<task-id>/review/confirmation.json \
  --builder tools/paper_repro/examples/fallback_template_builder.py \
  --lab-config /home/DataTransfer/RFRL39_AgentHarness/restricted/lab_config.json \
  --baseline /home/DataTransfer/RFRL39_AgentHarness/evidence_1123/real_curve_bundle/direct_run_1_metrics.json
```

### 3. 运行测试

```bash
python3 -m unittest discover -s tools/paper_repro/tests -q
python3 -m unittest discover -s tools/repro/tests -q
python3 -m unittest discover -s harness/tests -q
```

## 十、已知限制与未完成项

### 1. 正式人工确认未完成

本次联调确认文件为：

```text
confirmer = LOCAL-TEST-ONLY
source = VM real Spectre integration dry run; not final human approval
```

因此只能证明“确认后继续运行”的链路，不能作为正式人工验收。

### 2. 叶柳正式模板构建器未交付

当前使用：

```text
paper-repro-fallback-template-builder
```

基于现有 `dense_integration_1123` 模板完成真实联调。需由组长确认 fallback adapter 是否满足正式交付口径。

### 3. 设计适用性仍为 needs_review

- M8 饱和余量约为 -62.3157 mV。
- M10 存在几何/模型范围告警，scale=0.9 的影响尚未确认。
- 输入幅度允许偏差容差未最终定义。

### 4. 叶柳审核仍未完成

叶柳需要审核当前规格、字段来源、模板接口和参数映射，审核范围仅限“当前流程回归”。审核清单位于：

```text
docs/reproduction/paper-to-repro-20261124/ye_liu_review.md
```

### 5. PR 等待评审和合并

PR #4 已创建，但没有执行合并。
## 十一、回滚信息

功能分支可以安全撤销：

```bash
git switch codex/harness-v01
git branch -D feat/paper-to-repro-20261124
```

如果远端也需要撤销：

```bash
git push origin --delete feat/paper-to-repro-20261124
```

不要对 `codex/harness-v01` 使用强制推送。

本地快速验证补丁和回滚快照仍保留在 `11.24` 中。

## 十二、最终结论

```text
技术联调：PASS
真实 Spectre：PASS
五项指标比较：PASS
设计适用性：needs_review
正式人工确认：未完成
叶柳正式模板构建器：未交付，使用 fallback adapter
PR #4：Open，等待评审与合并
```

本次交付达到“可运行版本 + 完整技术联调”的要求，但不能标记为最终设计验收通过。


## 十三、给叶柳的接手说明

本节用于把当前结果完整交给叶柳复核、补正式模板构建器和完成正式人工确认。

### 1. 虚拟机中的正式 Git 工作区

真实远端 clone：

```text
/home/DataTransfer/RFRL39_AgentHarness/analog-agent-harness-git
```

Git 信息：

```text
远端：git@github.com:zyn070909-alt/analog-agent-harness.git
目标分支：codex/harness-v01
功能分支：feat/paper-to-repro-20261124
基线提交：3becf96
主功能提交：71a10db
修复与证据提交：02edb48
远端分支 HEAD：02edb48
PR：#4
```

进入方式：

```bash
cd /home/DataTransfer/RFRL39_AgentHarness/analog-agent-harness-git
git status --short --branch
git log --oneline --decorate -4
```

不要修改或强制推送 `codex/harness-v01`。当前改动只在功能分支和 PR #4 中。

### 2. 当前可运行的 VM 代码目录

除正式 Git clone 外，当前还保留了解压版本：

```text
/home/DataTransfer/RFRL39_AgentHarness/paper-repro-vm-20261124-v2/analog-agent-harness
```

该目录用于本地验证和快速复现。正式提交以 Git clone 目录为准。

### 3. 当前真实联调任务目录

```text
/home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/real-integration-v2
```

该目录包含：

- `state.json`
- `review/confirmed_spec.json`
- `review/confirmation.json`
- `review/confirmation_report.json`
- `build/task/build_manifest.json`
- `build/task/circuit-interface/`
- `run/run_result.json`
- `report/final_report.md`
- `run_continue.console.log`

该目录包含受限网表副本，不能提交到 Git。

### 4. 当前真实联调输入来源

模板来源：

```text
/home/DataTransfer/RFRL39_AgentHarness/dense_integration_1123
```

基准来源：

```text
/home/DataTransfer/RFRL39_AgentHarness/evidence_1123/real_curve_bundle/direct_run_1_metrics.json
```

实验室本地配置：

```text
/home/DataTransfer/RFRL39_AgentHarness/restricted/lab_config.json
```

模型根目录：

```text
/home/project/SMIC110MMRF/FBH
```

叶柳原有工作目录，仅供只读参考：

```text
/home/DataTransfer/RFRL39_YeLiu/tc2-integration.jlAKux
/home/DataTransfer/RFRL39_YeLiu/tc2-dense-1123.AbAHSw
```

不要直接修改叶柳原目录。

### 5. 当前模板参数映射

当前 fallback adapter 使用以下映射：

```text
温度 -> netlist 参数 temperature
VDD  -> V0.dc
CL   -> C1.c
输入幅度 -> V1.mag
Ib   -> parameters.json: Ib
Cc   -> parameters.json: Cc
Rz   -> parameters.json: Rz
W1/W2/L1/L2 -> netlist 参数 W1/W2/L1/L2
AC 扫描 -> ac.start / ac.stop / ac.dec
Noise 扫描 -> noise.start / noise.stop / noise.dec
```

叶柳需要确认这些映射是否与正式模板一致。如果正式模板使用其他参数名，应提供新的映射，不应修改通用代码写死。

### 6. 模拟和指标定义

```text
分析：AC
AC 扫描：0.01 Hz - 1 GHz，100 points/decade
Noise 扫描：0.01 Hz - 1 GHz，100 points/decade
输入：1 V differential
VDD：3.3 V
CL：4 pF
温度：27 degC
测量：差模输入、相位解缠、输入电压归一化
噪声单位：V/sqrt(Hz)
```

### 7. 真实联调结果

```text
模板构建：success
真实 Spectre：success
runner 返回码：0
参数一致性：success
结果新鲜度：success
指标比较：PASS
```

五项指标：

| 指标 | 结果 |
|---|---:|
| 低频平台增益 | 111.58646998099722 dB |
| 3 dB 带宽 | 43.427437437229216 Hz |
| UGF | 13666578.533096895 Hz |
| PM | 44.745805116538946 deg |
| 10 Hz 输入等效噪声 | 1.78929e-6 V/sqrt(Hz) |

### 8. 脱敏联调证据包

留存在虚拟机：

```text
/home/DataTransfer/RFRL39_AgentHarness/real_integration_v2_sanitized_20261124.tar.gz
```

SHA256：

```text
2e1204d637764f165d2cf74fae293bb140d683c21bd15b79a25fe4c24b744a77
```

该包包含状态、最终报告、比较结果、确认报告和构建清单，不包含真实网表副本、模型、PSF 或完整 Spectre 日志。

### 9. Git 中可查看的交付文件

```text
tools/paper_repro/
tools/paper_repro/README.md
tools/paper_repro/examples/fallback_template_builder.py
tools/paper_repro/examples/tc2_stage.base_spec.json
tools/paper_repro/vm/README.md
tools/paper_repro/vm/vm_paths.example.env
tools/paper_repro/vm/lab_config.vm.example.json
docs/reproduction/paper-to-repro-20261124/field_sources.md
docs/reproduction/paper-to-repro-20261124/template_interface.md
docs/reproduction/paper-to-repro-20261124/real_integration_report.md
docs/reproduction/paper-to-repro-20261124/real_integration_summary.json
```

### 10. 叶柳接手后需要完成的工作

#### 10.1 确认模板接口

正式模板构建器建议接口：

```bash
python build_tc2_template.py \
  --spec /absolute/path/confirmed_spec.json \
  --task-dir /absolute/path/new_task_dir \
  --lab-config /absolute/path/local_lab_config.json
```

必须输出：

```text
task-dir/
├── circuit-interface/
│   ├── parameters.json
│   ├── netlist/input.scs
│   └── run_once.py
└── build_manifest.json
```

返回码：

```text
0 成功
2 规格无效、未确认或包含不支持字段
3 模板生成或一致性检查失败
```

#### 10.2 确认当前 fallback adapter 是否接受

当前使用：

```text
paper-repro-fallback-template-builder
```

它复制现有 `dense_integration_1123`，清除旧结果并写入确认规格。需由叶柳和组长确认：

- 是否可以作为本轮正式模板实现。
- 是否必须替换为叶柳独立构建器。
- 是否需要补充更多器件参数或连接检查。

#### 10.3 完成真实人工确认

当前确认文件仍为：

```text
confirmer = LOCAL-TEST-ONLY
source = VM real Spectre integration dry run; not final human approval
```

叶柳需要：

- 审核 13 个候选字段。
- 确认模型、尺寸、偏置、测试条件和扫描定义。
- 在确认文件中写入真实确认人、确认时间和来源。
- 记录确认内容及版本。

#### 10.4 确认设计限制

仍需明确：

- M8 饱和余量约 -62.3157 mV 是否允许作为回归基准。
- M10 几何/模型范围 warning 是否接受。
- scale=0.9 对有效尺寸的影响。
- 输入幅度允许偏差容差。

### 11. 叶柳可直接运行的复现命令

进入正式 clone：

```bash
cd /home/DataTransfer/RFRL39_AgentHarness/analog-agent-harness-git
```

运行测试：

```bash
export PYTHONUTF8=1
export PYTHONIOENCODING=utf-8

python3 -m unittest discover -s tools/paper_repro/tests -q
python3 -m unittest discover -s tools/repro/tests -q
python3 -m unittest discover -s harness/tests -q
```

查看真实联调报告：

```bash
sed -n '1,220p' \
  /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/real-integration-v2/report/final_report.md
```

查看联调状态：

```bash
cat \
  /home/DataTransfer/RFRL39_AgentHarness/paper_repro_runs/real-integration-v2/state.json
```

查看 PR：

```text
https://github.com/zyn070909-alt/analog-agent-harness/pull/4
```

### 12. 禁止事项

- 不要把真实网表、模型、PSF、完整日志或实验室运行目录提交 Git。
- 不要修改 `docs/reproduction/tc2-stage-20261123` 的回归参考值。
- 不要修改 `codex/harness-v01` 基线数据。
- 不要强制推送到 `codex/harness-v01`。
- 不要把 API key、Git 凭据或实验室许可证写入仓库。
- 不要在未确认前把设计适用性改为 `true`。

### 13. 交接验收标准

叶柳接手后应确认：

```text
[ ] 当前 PR #4 的代码和文档可读
[ ] fallback adapter 是否接受
[ ] 参数映射与正式模板一致
[ ] 真实 Spectre 结果可复现
[ ] 13 个规格字段可由实际确认人批准
[ ] M8/M10/scale/tolerance 的处理口径明确
[ ] Git 中不包含受限文件
[ ] PR 评审意见已处理
```

最终状态仍应以报告中的 `needs_review` 为准，不能在人工确认完成前写成整体 PASS。
