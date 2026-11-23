#!/usr/bin/env bash
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"
cd "$REPO_ROOT"

export PYTHONUTF8=1
export PYTHONIOENCODING=utf-8

"$PYTHON_BIN" -m unittest discover -s tools/paper_repro/tests -v
"$PYTHON_BIN" -m unittest discover -s tools/repro/tests -v
"$PYTHON_BIN" -m unittest discover -s harness/tests -v