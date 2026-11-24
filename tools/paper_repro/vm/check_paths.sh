#!/usr/bin/env bash
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

echo "REPO_ROOT=$REPO_ROOT"
echo "RUNS_DIR=$RUNS_DIR"
echo "RESTRICTED_DIR=${RESTRICTED_DIR:-}"
echo "EVIDENCE_FILE=${EVIDENCE_FILE:-}"
echo "SPEC_TEMPLATE=${SPEC_TEMPLATE:-}"
echo "BASELINE=${BASELINE:-}"
echo "LAB_CONFIG=${LAB_CONFIG:-}"
echo "BUILDER=${BUILDER:-}"
echo "YE_LIU_TEMPLATE_ROOT=${YE_LIU_TEMPLATE_ROOT:-}"

require_file "paper_repro.py" "$REPO_ROOT/tools/paper_repro/paper_repro.py"
require_file "evidence" "$EVIDENCE_FILE"
require_file "spec template" "$SPEC_TEMPLATE"
mkdir -p "$RUNS_DIR"

if [[ -n "${BASELINE:-}" && -f "$BASELINE" ]]; then echo "BASELINE: OK"; else echo "BASELINE: 尚未提供"; fi
if [[ -n "${LAB_CONFIG:-}" && -f "$LAB_CONFIG" ]]; then echo "LAB_CONFIG: OK"; else echo "LAB_CONFIG: 尚未提供"; fi
if [[ -n "${BUILDER:-}" && -f "$BUILDER" ]]; then echo "BUILDER: OK"; else echo "BUILDER: 尚未提供"; fi
if [[ -n "${YE_LIU_TEMPLATE_ROOT:-}" && -d "$YE_LIU_TEMPLATE_ROOT" ]]; then echo "YE_LIU_TEMPLATE_ROOT: OK"; else echo "YE_LIU_TEMPLATE_ROOT: 尚未提供或路径不同"; fi