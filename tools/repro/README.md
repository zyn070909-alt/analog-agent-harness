# Reproduction Tools

Standard-library-only reproduction validation and measurement CLI.

## Commands

```bash
python3 repro_cli.py validate --spec examples/repro_spec.example.json
python3 repro_cli.py extract --spec examples/repro_spec.example.json --input examples/metrics_candidate.json
python3 repro_cli.py compare --spec examples/repro_spec.example.json --baseline examples/metrics_baseline.json --candidate examples/metrics_candidate.json --report examples/comparison_report.md
python3 repro_cli.py run --spec examples/repro_spec.example.json --runner examples/fake_run_once.py --workdir examples/demo_workdir --baseline examples/metrics_baseline.json --report examples/run_demo_report.md
```

## Inputs

- `repro_spec.example.json`: reproduction specification. Missing or unconfirmed model, dimensions, bias, test conditions, measurement settings, or tolerances produce `needs_review`.
- `metrics_baseline.json` / `metrics_candidate.json`: desensitized sample metrics with AC response data.
- `fake_run_once.py`: offline runner used to validate the Spectre-chain integration path.

## Outputs

- `extracted_metrics.output.json`: low-frequency plateau gain, 3 dB bandwidth, UGF, phase at UGF, PM, and noise value/unit.
- `comparison_report.json` / `.md`: per-metric absolute/relative error, tolerance, pass/fail, and overall result. Any single failed item fails the whole comparison.
- `run_demo.output.json`: end-to-end sample runner output and comparison.

## Exit codes

```text
0  PASS / measurable
2  needs_review (missing, unconfirmed, or invalid spec fields)
3  unmeasurable / runner failure
4  baseline comparison failure
```

## Real Spectre integration

The `run` command only invokes the supplied runner. It does not bypass validation or read stale results.

```bash
python3 repro_cli.py run \
  --spec /path/to/repro_spec.json \
  --runner /path/to/circuit-interface/run_once.py \
  --workdir /path/to/circuit-interface \
  --baseline /path/to/manual_baseline.json \
  --output /path/to/result.json \
  --report /path/to/report.md
```

The real Spectre execution is intentionally deferred to the afternoon. The offline sample runner validates the integration path without starting Spectre.

## Tests

```bash
python3 -m unittest discover -s tests -v
```