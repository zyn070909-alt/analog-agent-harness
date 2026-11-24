# Reproduction Tools

Standard-library-only reproduction validation, AC extraction, comparison, and Spectre curve export toolkit.

## Commands

```bash
python3 repro_cli.py validate --spec examples/repro_spec.example.json
python3 repro_cli.py extract --spec examples/repro_spec.example.json --input examples/metrics_candidate.json
python3 repro_cli.py compare --spec examples/repro_spec.example.json --baseline examples/metrics_baseline.json --candidate examples/metrics_candidate.json --report examples/comparison_report.md
python3 repro_cli.py convert --input examples/circuit_spec.example.json --mapping examples/field_mapping.example.json --output examples/converted_repro_spec.json --report examples/conversion_report.json
python3 repro_cli.py export --workdir /path/to/circuit-interface --output /tmp/spectre_curves.json
python3 repro_cli.py run --spec examples/repro_spec.example.json --runner examples/fake_run_once.py --workdir examples/demo_workdir --baseline examples/metrics_baseline.json --report examples/run_demo_report.md
```

## Required fields

The main case requires all of the following. Missing or unconfirmed fields produce `needs_review`.

- `model.name`, `model.corner`, `model.confirmed`
- `dimensions.W1`, `W2`, `L1`, `L2`
- `bias.Ib`, `Cc`, `Rz`
- `test_conditions.temperature_c`
- `test_conditions.vdd_v`
- `test_conditions.input_amplitude_v`
- `test_conditions.load_capacitance_f`
- `measurement.differential`, `normalization`, `phase_unwrap`, `noise_unit`
- `tolerance.gain_db`, `bw_hz`, `ugf_hz`, `pm_deg`, `noise`

Main-case config:

```text
examples/tc2_stage.main_spec.json
```

It remains `needs_review` until CL and VDD are confirmed by the lab data owner.

## SI normalization

All quantities are normalized to SI internally. Example:

```text
1000 nV/sqrt(Hz) -> 1e-6 V/sqrt(Hz)
```

Unsupported units are rejected. Changing only the unit label is not allowed.

## Run isolation and verification

`run` performs these checks before and after invoking the runner:

1. Validate the reproduction spec.
2. Apply confirmed bias and test conditions to the work directory.
3. Patch mapped netlist parameters and fail if a required mapped parameter is absent.
4. Move old `metrics.json` and `run_manifest.json` into `.repro_tool_backups/<timestamp>/`.
5. Invoke the runner.
6. Require newly generated `metrics.json` and `run_manifest.json`.
7. Require manifest `status=success`, parameter consistency and freshness checks.
8. Compare manifest requested/simulated values and `metrics.design_variables` against the spec.
9. Export PSF AC/noise curves when `execution.require_psf_curves=true`.
10. Extract metrics only from the new run.

A runner that exits 0 but generates no new results fails immediately. Existing stale metrics are never reused.

## Regression workflow

`run --regression-mode` allows a known regression case to run while keeping `baseline_suitability_confirmed=false`. The output records `workflow_mode=regression` and `design_suitability_status=needs_review`; it does not change the design acceptance state. Without the flag, the same specification remains blocked by `needs_review`.

If `metrics.json` already contains an inline AC curve, `run` uses those points directly and does not invoke the external `psf` exporter. Curves absent from `metrics.json` still use the existing PSF export path.

## Real Spectre command

After the main-case fields are confirmed:

```bash
python3 tools/repro/repro_cli.py run \
  --spec tools/repro/examples/tc2_stage.main_spec.json \
  --runner circuit-interface/run_once.py \
  --workdir circuit-interface \
  --baseline /path/to/manual_baseline.json \
  --output /path/to/result.json \
  --report /path/to/report.md
```

The runner calls the existing circuit-interface. For real PSF data, the tool invokes `psf -i` on `psf_python/ac.ac` and `psf_python/noise.noise`, then passes the exported curves to the new extractor for BW/UGF/PM/noise calculation.

Standalone export:

```bash
python3 tools/repro/repro_cli.py export \
  --workdir circuit-interface \
  --output /tmp/spectre_curves.json
```

## Inputs and outputs

- `examples/repro_spec.example.json`: desensitized valid sample
- `examples/repro_spec.missing.json`: deliberately incomplete sample
- `examples/tc2_stage.main_spec.json`: main case with unresolved CL/VDD fields
- `examples/circuit_spec.example.json`: source-schema example
- `examples/field_mapping.example.json`: explicit source-to-canonical mapping
- `examples/converted_repro_spec.json`: converter output
- `examples/metrics_baseline.json` / `metrics_candidate.json`
- `examples/extracted_metrics.output.json`
- `examples/comparison_report.json` / `.md`
- `examples/run_demo.output.json` / `run_demo_report.md`

## Exit codes

```text
0  PASS / measurable
2  needs_review: missing, unconfirmed, invalid unit, or missing mapped netlist parameter
3  unmeasurable / runner failure / stale or missing new result / manifest mismatch
4  baseline comparison failure
```

## Tests

```bash
python3 -m unittest discover -s tests -v
```

Current result: 17/17 PASS.
## Converter output

The `--output` file contains only the canonical reproduction spec consumed by `run`. Conversion and validation reports are written separately via `--report`.

## Differential normalization

When the AC curve is raw (`ac_already_normalized=false`), the tool subtracts `20*log10(input_amplitude_v)` before calculating plateau gain, BW, UGF, phase, and PM. Output records `normalization_applied`, `normalization_input_amplitude_v`, and `*_source=ac_curve`.
