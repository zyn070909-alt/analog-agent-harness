# 证据文件说明

## real_llm/

真实 `codex exec` 抽取证据：

- `invocation.json`：provider、命令、返回码、输入和输出哈希。
- `prompt.txt`：实际发送给 LLM 的完整提示和证据包。
- `codex_last_message.json`：LLM 原始结构化输出。
- `codex.stdout.log`、`codex.stderr.log`：实际调用记录。
- `extraction_result.json`：规则校验后的字段结果。
- `candidate_spec.json`：候选规格。
- `rule_report.json`：规则报告。
- `confirmation.json`、`confirmed_spec.json`：本地测试确认和确认规格。
- `build_check.json`、`run_result.json`、`final_report.md`：本地脱敏链路结果。

## real_integration_v2/

来自虚拟机真实 Spectre 联调的脱敏证据：

- `real_integration_v2_sanitized_20261124.tar.gz`：原始脱敏附件。
- `.sha256`：附件校验值。
- `state.json`：阶段状态、命令、返回码和文件哈希。
- `final_report.md`：完整运行报告。
- `run_result.json`：运行、测量和比较结果。
- `confirmed_spec.json`：确认规格。
- `confirmation_report.json`：确认记录。
- `build_manifest.json`：构建清单和文件哈希。
- `run_continue.console.log`：真实联调控制台输出。

该目录不包含真实网表内容、模型文件、PSF 或完整 Spectre 日志。


## 哈希校验

- `SHA256SUMS.txt`：按 Git 中最终脱敏文件的内容生成，适用于：

  ```bash
  sha256sum -c SHA256SUMS.txt
  ```

- `ORIGINAL_EVIDENCE_HASHES.json`：记录来自真实 VM 联调包和原始本地运行的来源哈希，仅用于来源追溯，不对应 Git 检出后的文件字节。
- `.gitattributes` 强制本证据目录使用 LF，避免 Windows/Linux 检出造成哈希漂移。
