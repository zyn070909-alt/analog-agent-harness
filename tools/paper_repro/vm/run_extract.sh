#!/usr/bin/env bash
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

TASK_DIR="${1:-}"
require_file "evidence" "$EVIDENCE_FILE"
require_file "spec template" "$SPEC_TEMPLATE"

ARGS=(
  "$PYTHON_BIN" "$REPO_ROOT/tools/paper_repro/paper_repro.py" extract
  --evidence "$EVIDENCE_FILE"
  --spec-template "$SPEC_TEMPLATE"
  --runs-dir "$RUNS_DIR"
  --llm-provider "${LLM_PROVIDER:-openai}"
  --llm-timeout-s "${LLM_TIMEOUT_S:-600}"
)

if [[ -n "$TASK_DIR" ]]; then ARGS+=(--task-dir "$TASK_DIR"); fi
if [[ "${LLM_PROVIDER:-}" == "openai" ]]; then ARGS+=(--llm-config "$LLM_CONFIG"); fi
if [[ "${LLM_PROVIDER:-}" == "fixture" ]]; then ARGS+=(--llm-fixture "$LLM_FIXTURE"); fi

cd "$REPO_ROOT"
exec "${ARGS[@]}"