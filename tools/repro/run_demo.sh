#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
python3 repro_cli.py run \
  --spec examples/repro_spec.example.json \
  --runner examples/fake_run_once.py \
  --workdir examples/demo_workdir \
  --baseline examples/metrics_baseline.json \
  --output examples/run_demo.output.json \
  --report examples/run_demo_report.md