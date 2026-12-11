# Day 1 sprint evidence

## Phase margin and verification

`design_opamp` and `size_opamp` use the shared Spectre PSF parser. Each successful result reports `measurements.ac.phase_margin_deg`, including each measured sizing candidate. The parser computes the complex differential transfer function `H = Vout / (Vinp − Vinn)`, unwraps its phase across the sweep, and interpolates both phase and log frequency at the first descending 0 dB crossing. Phase margin is `180° + phase(H at UGF)`. Both UGF and phase margin are null when the sweep has no crossing.

- RFRL39 Linux, `RUSTFLAGS="-D warnings" cargo test --locked` → **55 passed, 0 failed, 0 warnings**. The new test covers input phase, phase unwrapping, crossing interpolation, and a sweep without a crossing.
- Mac, `RUSTFLAGS="-D warnings" cargo check --locked` → passed, 0 warnings. SHA-256 checks confirmed identical `Cargo.toml`, `Cargo.lock`, and `src/opamp/run.sh` on both hosts, matching the pre-change hashes.
- Web restarted from PID 616428 to 709936 with the same environment and returned HTTP 200 at `127.0.0.1:8765`. Xvnc `:55` (PID 361246), Virtuoso CIW (361473), and its authenticated Bridge daemon (361935) were live. noVNC at `127.0.0.1:6080/vnc.html` returned HTTP 200.

## SMIC55 basic op amp

One live turn with `deepseek-v4.1-flash-1017`, session `1796963051627380612-710007-0`. Observation 5 analyzed `basic-opamp.g13c8nt4/input.scs` and found `MN1/MN2`, `MP1/MP2`, and `MNTAIL/MNREF` as matched pairs. The sensitive-net list was `mirror`, `vinp`, `vout`, `vinn`, and `ibias`. Observation 6 was `size_opamp`, with `native_oa=false`, a 12-trial budget, and four trials run. Trial 4 met all requested constraints (≥38 dB, ≥50 MHz, ≤120 µA, and 0.50–0.85 V).

| Measurement | Baseline, trial 1 | Selected, trial 4 |
| --- | ---: | ---: |
| `low_freq_gain_db` (dB at 1 Hz) | 35.92952653683386 | 39.16996686397771 |
| `ugf_hz` (Hz) | 47681844.25020327 | 50369328.67766574 |
| UGB (MHz) | 47.68184425020327 | 50.36932867766574 |
| `phase_margin_deg` (°) | 87.63081290019544 | 80.63259905540693 |
| `idd_a` (A) | 0.00007709399323288482 | 0.00007766909625170026 |
| Supply current (µA) | 77.09399323288482 | 77.66909625170026 |
| `vout_v` (V) | 0.6872172012747545 | 0.6996141277830601 |
| Spectre errors | 0 | 0 |
| `criteria_met` | false | true |

All four on-disk `spectre.log` files reported 0 errors, 0 warnings, and 2 notices. Independent calculation from each raw `psf/openloop.ac` reproduced UGF and phase margin.

- Baseline `run_dir` — `/home/RFRL39/smic55_opamp_test/basic-opamp.AcMDIyC2`
- Selected `run_dir` — `/home/RFRL39/smic55_opamp_test/basic-opamp.bMGqUPdj`

## Virtuoso OA routing and readback

Project `/home/project/SMIC110MMRF/ZYN`. The deterministic tool sequence copied `ZYN_BRIDGE_DAY1/inv_fix_KMHIBp/layout` into the initially absent `ZYN_BRIDGE_DAY1/inv_cand_routed_day1/layout`, then extended the four existing port connections on a grid derived from their OA pin figures. `analog_route_layout` used `analog_aware` and `emit_skill=true`, producing 5.25 µm of wire and one layer transition. The write evaluated the four generated `dbCreatePath` commands, used the PDK's `M2_M1` via definition, assigned the new figures to their existing nets, and saved the candidate with `dbSave` and `verify_cellview`.

An independent read-only reopen found **29 → 33 shapes** and **0 → 1 vias**. The additions were M1 paths on `gnd`, `vdd`, and `in`, an M2 path on `out`, and the `out` via at (3.0, −9.5) µm. Instances `NM0` and `PM0` and ports `gnd`, `vdd`, `in`, and `out` were present after saving. `geOpen` opened the candidate in mode `r`, and X11 showed the Virtuoso “Reading” window on `:55`.

| OA step | Session | Observation |
| --- | --- | ---: |
| Read baseline geometry | `1796963086538328300-710421-0` | 1 |
| Read PDK via definitions | `1796963114071789563-710776-0` | 1 |
| Copy to candidate | `1796963177779424949-711490-0` | 1 |
| Generate analog-aware route | `1796963195481010416-712072-0` | 1 |
| Write, verify, and independently reopen | `1796963214623709213-712389-0` | 1, 2 |
| Open read-only and raise window | `1796963247524954968-712882-0` | 1 |

The baseline before-and-after SHA-256 manifests matched byte-for-byte.

| Baseline file | SHA-256 before and after |
| --- | --- |
| `layout.oa` | `387c157882ad852a070b7bd39226253d50897ccd9c5c4057312314e6b118cf9d` |
| `master.tag` | `0547da475c6495aab98e43894e8e330ed09303a205699e8413c35388b6906a05` |
| `thumbnail_128x128.png` | `34d6dd3f4570ac3a666c4ca615cffa193109a2638fd6d3c126ae097154e54` |

Remote evidence directory is `/home/RFRL39/ic-agent-audit/day1-evidence.Zxe9RmNE`. It contains the CLI observation JSON, checksum manifests, Cargo and Spectre verification logs, generated SKILL in `inverter-router-generated.il`, applied SKILL in `inverter-candidate-applied.il`, and the X11 window receipt in `services-and-window.txt`. Candidate OA is in `/home/project/SMIC110MMRF/ZYN/ZYN_BRIDGE_DAY1/inv_cand_routed_day1/layout`.
