# SMIC110 six-transistor OTA live verification

Run on 2026-12-12 on the lab Linux host at `/home/project/SMIC110MMRF/ZYN`, with the Virtuoso Bridge on `DISPLAY=:55`. Deterministic function requests drove the production `ic-agent` dispatcher. Spectre, Virtuoso OA, Calibre LVS and Calibre xRC ran on the lab host.

## Spectre sizing

The OTA uses an NMOS differential pair, a PMOS load mirror and an NMOS bias mirror. The parameterized [testbench](evidence/smic110_v2/ota_smic110_param.scs) uses `n12` and `p12` at TT, 27 °C, 1.2 V supply, 0.65 V input common-mode, 30 µA bias and 1 pF load. Its MOS model include matches the `tt` include in `finish_mpmmmlfy/pre/input.scs`. Spectre `23.1.0.242.isr1` completed both trials with 0 errors and 0 warnings.

| Metric | Constraint | Trial 1 | Trial 2 |
| --- | ---: | ---: | ---: |
| Gain at 1 Hz (dB) | ≥ 36 | 38.837731762 | 41.143933804 |
| UGB (MHz) | ≥ 40 | 29.957351293 | 45.798163272 |
| Phase margin (°) | ≥ 70 | 88.922474242 | 87.552110393 |
| Supply current (µA) | ≤ 90 | 58.665051264 | 59.197509889 |
| DC output (V) | 0.45–0.85 | 0.744380518 | 0.742789359 |

Trial 1 missed the UGB constraint. `optimize_circuit_params` widened each input device from 2 to 8 µm and stopped with all five constraints met in Trial 2. The other devices remained 6 µm wide. All six lengths were 0.5 µm. The [optimizer receipt](evidence/smic110_v2/optimizer.json) records the exact values and the run directories `ic_agent_runs/spectre_sim_1797043444578074281_26526_0` and `ic_agent_runs/spectre_sim_1797043445207261717_26526_1`, relative to ZYN.

## Automatic layout and extraction

- The [three-layer GNN receipt](evidence/smic110_v2/gnn.json) identifies all three matched pairs on the [optimized CDL](evidence/smic110_v2/ota_smic110.cdl) and classifies `mirror`, `vinp`, `vout`, `vinn` and `ibias` as sensitive.
- `analog_place_layout` emitted [placement SKILL](evidence/smic110_v2/place.json) with zero estimated overlaps and zero symmetry error. The Bridge saved and read back `ZYN_BRIDGE_DAY1/ota_smic110_v2_auto/layout`. `virtuoso_extract_pins` returned 38 transformed pin shapes.
- `analog_route_layout` consumed the CDL terminal mapping, OA pin boxes and the GNN hints. It routed 8/8 nets with 121.910 µm of wire, 35 vias and 0.000 µm input-route symmetry mismatch. The generated placement and routing geometry was applied without manual SKILL edits. The [independent OA readback](evidence/smic110_v2/oa-readback.json) returned 6 instances, 8 nets, 6 ports, 90 shapes and 35 vias.
- `run_calibre_flow` returned [LVS CORRECT](evidence/smic110_v2/lvs.report), with 6 matched ports, 8 matched nets and 6 matched MOS devices after transformation. With the installed foundry **1P6M TT** deck and associated xRC rules, the extraction comparison was also CORRECT and the three xRC stages completed with exit codes 0/0/0. The [PEX receipt](evidence/smic110_v2/calibre-6m.json) reports 330 resistors and 408 capacitors in the distributed HSPICE output. The verified layout routes on M1/M2.
- The [1P5M attempt](evidence/smic110_v2/calibre-5m.json) separately passed LVS. xRC exited 4 in the database stage because the original `CZC/Calibre/PEX/.../rules.C` include was unavailable. The reported parasitics are specific to the 1P6M deck, and a 1P5M extraction remains pending.

Lab receipts and Calibre run output are under `/home/project/SMIC110MMRF/ZYN/ic_agent_runs/smic110_v2_verify/`. The 1P6M run is in its child directory `ic_agent_runs/calibre_ota_smic110_v2_auto_1797043806302970345_35422_0`. The original PDK decks were read in place and run-local copies supplied the run directives.

## Rust and baseline checks

The router now supports SMIC110 alongside its existing SMIC55 physical mode and emits SMIC110 port text on `M1TXT`/`M2TXT`. The configured LVS wrapper removes deck-supplied design inputs before setting the candidate paths and primary names. Linux `RUSTFLAGS="-D warnings" cargo test --locked` passed 106 tests with zero failures and zero compiler warnings. macOS `RUSTFLAGS="-D warnings" cargo check --locked` passed. The rebuilt `ic-agent web` returned HTTP 200 on port 8765 after restart. SHA-256 manifests matched for all three files beneath `ZYN_BRIDGE_DAY1/inv_fix_KMHIBp`.
