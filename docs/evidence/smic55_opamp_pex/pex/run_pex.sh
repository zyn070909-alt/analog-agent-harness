#!/usr/bin/env bash
set -euo pipefail
XRC=$1
stage() {
  local label=$1 rc=0
  shift
  calibre "$@" > "$label.log" 2>&1 || rc=$?
  printf '%s exit=%s\n' "$label" "$rc" | tee -a exit-status.txt
  if test "$rc" -ne 0; then
    grep -nE 'ERROR:' "$label.log" | tail -25 || true
    exit "$rc"
  fi
}
: > exit-status.txt
stage 01_lvs_database -lvs -hier -hcell "$XRC/rulefiles/TYP/hcell_list" -spice svdb/basic_opamp.sp pex.svrf
grep -E 'CORRECT.*basic_opamp' lvs.rep
stage 02_extract_rc -xrc -pdb -rcc -xcell "$XRC/rulefiles/TYP/xcell_list" pex.svrf
stage 03_write_netlist -xrc -fmt -all pex.svrf
ls -l *scs*
