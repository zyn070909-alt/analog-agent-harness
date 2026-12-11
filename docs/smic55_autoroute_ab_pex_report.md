# Automatic SMIC55 six-transistor OTA routing comparison

Both automatically routed layouts matched the source in Calibre LVS and completed Calibre xRC and Spectre. In this matched pair, GNN-guided routing used 3 fewer vias and reduced the common weighted routing score by 9.46%. It added 3.000 µm of wire, 1 extracted resistor, and 24 extracted capacitors. Unity-gain frequency fell by 0.111447 MHz, while phase margin rose by 0.003104°.

## Shared setup

The two new OA cells use the same mirrored placement in `AnalogHarnessOpamp_G1hXDs0F`. Both contain MN1/MN2 at 19.685/0.910 µm, MP1/MP2 at 21.870/0.910 µm, and MNTAIL/MNREF at 8.000/0.500 µm, with one finger and unit multiplicity. `virtuoso_extract_pins` returned 38 pin shapes across six transistors per layout. The instance origins, orientations, masters and pin geometry of both candidates matched the protected reference layout.

The router used the same 0.5 µm M1/M2 grid, 0.18 µm metal width, port locations, tap locations and CDL connectivity on both sides. The flow joined the transformed pin boxes to the source connections, selected access points within those boxes, and reserved device metal and off-grid access geometry before searching the grid. The common tap placement included one shared N-well and one substrate tap. The emitted SKILL created `M1_GT`, `M2_M1`, `M1_NW` and `M1_SUB` vias and the six OA ports and labels. The authenticated `:56` Bridge applied the emitted SKILL to each freshly placed cell, called `dbSave` and reopened it read-only. Neither layout received manual route edits.

Standard A* received no net weights, sensitivity flags or symmetry pairs. The analog-aware run received the exact [router hints](evidence/smic55_autoroute_ab/gnn.json) from `gnn_analyze_netlist(calibre_ota_pex_run/source.cdl)`. This compares two complete routing configurations, including their mode defaults. The differences cannot be attributed to any one hint or routing cost in isolation.

## Measured results

| Metric | `basic_opamp_auto_std` | `basic_opamp_auto_gnn` | GNN − standard |
| --- | ---: | ---: | ---: |
| Routing mode | `standard_astar` | `analog_aware` | |
| Automatically routed nets | 8/8 | 8/8 | 0 |
| `total_wirelength_um` | 101.669 | 104.669 | +3.000 |
| `total_vias` | 34 | 31 | −3 |
| `crosstalk_adjacencies`, raw receipt | 0¹ | 2 | |
| `symmetry_mismatch_um`, raw receipt | 0¹ | 0 | |
| `parasitic_cost_score`, raw receipt | 250.669350¹ | 741.786301 | |
| Sensitive adjacencies, common evaluation | 3 | 2 | −1 |
| Reflected route mismatch, common evaluation (µm) | 0 | 0 | 0 |
| Routing cost, common GNN weights | 819.289629 | 741.786301 | −77.503328 |
| Routing cost, common unit weights | 250.669350 | 243.094350 | −7.575000 |
| OA readback, shapes / vias | 77 / 34 | 80 / 31 | +3 / −3 |
| Calibre LVS | **CORRECT** | **CORRECT** | |
| LVS matched ports / nets / devices | 6 / 8 / 6 | 6 / 8 / 6 | 0 / 0 / 0 |
| xRC LVS database / extract RC / format exit codes | 0 / 0 / 0 | 0 / 0 / 0 | |
| xRC `resistor_count` | 866 | 867 | +1 |
| xRC `capacitor_count` | 329 | 353 | +24 |
| Spectre DC/AC errors / warnings | 0 / 1 | 0 / 1 | 0 / 0 |
| `low_freq_gain_db` at 1 Hz | 39.176269 | 39.180156 | +0.003887 |
| `ugf_mhz` | 50.192973 | 50.081526 | −0.111447 |
| `phase_margin_deg` | 80.348312 | 80.351416 | +0.003104 |
| `idd_ua` | 77.517473 | 77.396310 | −0.121162 |
| `vout_v` | 0.701819251 | 0.702649769 | +0.000830518 |

¹ The standard A* receipt has no sensitivity set or symmetry pairs, so its zero counts carry no measurement of either property. Its raw cost uses unit weights. The shared evaluation applies the same sensitivity set, symmetry pair and, in each cost row, weight vector to both completed routes. These hints were used only for evaluation of the standard route. Wirelength counts grid centerlines and off-grid access segments. Via totals include the gate and body contacts. Common adjacency and mismatch use route grid nodes. Router scores are geometric proxies. The extracted element counts describe netlist discretization and cannot establish a reduction in total capacitance or coupling.

[Full-precision results](evidence/smic55_autoroute_ab/metrics.json) · [Standard router receipt](evidence/smic55_autoroute_ab/std-route.json) · [Analog-aware router receipt](evidence/smic55_autoroute_ab/gnn-route.json) · [300-DPI comparison](figures/fig7_smic55_autoroute_std_vs_gnn_pex.png)

## Commercial-tool evidence

Calibre `v2023.2_16.9` used the project configuration for SMIC55 LVS and TYP xRC. Both LVS reports show 6 matched ports, 8 matched nets, 4 matched NMOS and 2 matched PMOS with zero unmatched objects. Both xRC database comparisons also report `CORRECT`. The tool runs the second stage only after a zero exit and correct database comparison, and runs the formatter only after a zero extraction exit. Both final receipts report exit 0 and a complete netlist. DRC was outside this experiment. This is one placement, one pair of routes and one process corner.

Spectre `23.1.0.242.isr1` used TT, 27 °C, VDD = 1.2 V, CL = 1 pF, VCM = 0.7 V and IBIAS = 40 µA for both trials. The 1 Hz–10 GHz AC sweep used 40 points per decade and two anti-phase 0.5 V input sources. The testbench uses the Calibre subcircuit port order and the unchanged xRC includes. Each run had one duplicate `scale` warning from loading both `tt` and `dio_tt`. Those sections specify the same scale. The external load is excluded from the extracted capacitor count. Gain and phase use (H=V_{mathrm{out}}/(V_{mathrm{inp}}-V_{mathrm{inn}})). Unity gain is interpolated on the log-frequency axis. Phase margin is 180° plus the unwrapped phase at that crossing.

| Evidence | Standard A* | GNN-guided |
| --- | --- | --- |
| OA reopen | [Readback](evidence/smic55_autoroute_ab/std-oa-readback.txt) | [Readback](evidence/smic55_autoroute_ab/gnn-oa-readback.txt) |
| Calibre flow | [Receipt](evidence/smic55_autoroute_ab/std-calibre.json), [LVS report](evidence/smic55_autoroute_ab/std-calibre/lvs/lvs.report), [xRC logs](evidence/smic55_autoroute_ab/std-calibre/xrc-log-tails.txt) | [Receipt](evidence/smic55_autoroute_ab/gnn-calibre.json), [LVS report](evidence/smic55_autoroute_ab/gnn-calibre/lvs/lvs.report), [xRC logs](evidence/smic55_autoroute_ab/gnn-calibre/xrc-log-tails.txt) |
| Spectre | [Testbench](evidence/smic55_autoroute_ab/std-spectre/input.scs), [log](evidence/smic55_autoroute_ab/std-spectre/spectre.log) | [Testbench](evidence/smic55_autoroute_ab/gnn-spectre/input.scs), [log](evidence/smic55_autoroute_ab/gnn-spectre/spectre.log) |

Both runs were on `RFRL39@10.161.120.118`.

| Artifact | Absolute path on the EDA host |
| --- | --- |
| Reference CDL passed to GNN | `/home/RFRL39/smic55_opamp_test/calibre_ota_pex_run/source.cdl` |
| Standard OA layout | `/home/RFRL39/smic55_opamp_test/AnalogHarnessOpamp_G1hXDs0F/basic_opamp_auto_std/layout/layout.oa` |
| GNN OA layout | `/home/RFRL39/smic55_opamp_test/AnalogHarnessOpamp_G1hXDs0F/basic_opamp_auto_gnn/layout/layout.oa` |
| Standard Calibre | `/home/RFRL39/smic55_opamp_test/ic_agent_runs/calibre_basic_opamp_auto_std_1796989283498753101_788202_0` |
| GNN Calibre | `/home/RFRL39/smic55_opamp_test/ic_agent_runs/calibre_basic_opamp_auto_gnn_1796989283498923520_788203_0` |
| Standard Spectre | `/home/RFRL39/smic55_opamp_test/batch2_autoroute/std-spectre` |
| GNN Spectre | `/home/RFRL39/smic55_opamp_test/batch2_autoroute/gnn-spectre` |

## Reproduction and protection checks

[Input preparation](evidence/smic55_autoroute_ab/prepare.py), the [temporary direct tool adapter](evidence/smic55_autoroute_ab/direct-tool-driver.patch), [Bridge apply and reopen](evidence/smic55_autoroute_ab/apply.py) and the [Spectre driver](evidence/smic55_autoroute_ab/run_spectre.py) describe the deterministic flow. The adapter called the production Rust tool functions directly without LLM mediation. Using the final router source, both [replayed receipts and emitted SKILL](evidence/smic55_autoroute_ab/route-replay.txt) were byte-identical. Recompute the numbers from both archived PSF sweeps with `python3 docs/evidence/smic55_autoroute_ab/measure.py docs/evidence/smic55_autoroute_ab`. The full sweep is available as [Bode CSV](evidence/smic55_autoroute_ab/bode.csv).

The [Batch 1 receipt](evidence/smic55_autoroute_ab/batch1-calibre-receipt.json) independently records configured LVS and 788 R / 192 C on the protected reference. The final Linux suite passed [64 of 64 tests](evidence/smic55_autoroute_ab/linux-test.log) with warnings denied. The macOS [locked check](evidence/smic55_autoroute_ab/mac-check.log) also passed with warnings denied. Both Cargo files retained their original SHA-256 digests. The [protection and service record](evidence/smic55_autoroute_ab/protection-check.txt) confirms unchanged protected layout digests and unchanged `:55` and `:56` Virtuoso and Bridge processes. noVNC returned HTTP 200. Only `ic-agent web` on 8765 was restarted and it returned HTTP 200.
