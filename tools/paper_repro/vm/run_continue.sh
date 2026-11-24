#!/usr/bin/env bash
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

if [[ $# -ne 2 ]]; then
  echo "用法: $0 <task-dir> <filled-confirmation.json>" >&2
  exit 2
fi

TASK_DIR="$1"
CONFIRMATION="$2"
require_dir "task directory" "$TASK_DIR"
require_file "confirmation" "$CONFIRMATION"
require_file "builder" "$BUILDER"
require_file "lab config" "$LAB_CONFIG"
require_file "baseline" "$BASELINE"

cd "$REPO_ROOT"
exec "$PYTHON_BIN" "$REPO_ROOT/tools/paper_repro/paper_repro.py" continue \
  --task-dir "$TASK_DIR" \
  --confirmation "$CONFIRMATION" \
  --builder "$BUILDER" \
  --lab-config "$LAB_CONFIG" \
  --baseline "$BASELINE"