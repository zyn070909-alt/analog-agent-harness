# PEX-feedback routing calibration for a six-transistor SMIC55 OTA

All three automatically routed layouts passed Calibre LVS, Calibre xRC and Spectre. The selected PEX-calibrated layout extracted **333 capacitor elements** and reached **50.231318 MHz** unity-gain bandwidth (UGB). That is -20 elements and +0.149792 MHz relative to the original GNN route, and +4 elements and +0.038345 MHz relative to standard A*.

## Circuit and shared setup

The OTA contains an NMOS differential pair MN1/MN2 (W/L = 19.685/0.910 µm), a PMOS mirror MP1/MP2 (21.870/0.910 µm), and an NMOS bias mirror MNTAIL/MNREF (8.000/0.500 µm). Each device uses one finger and unit multiplicity. All three OA layouts use the same mirrored placement in `AnalogHarnessOpamp_G1hXDs0F`. The auto-router joined the 38 transformed pin shapes returned by `virtuoso_extract_pins` to the Trial-4 CDL and used a 0.5 µm M1/M2 grid, 0.18 µm metal width, identical tap locations and the same six external ports.

## Calibration and measured response

The two prior runs were made through the [direct tool adapter](evidence/smic55_autoroute_ab/direct-tool-driver.patch) and have no live model session IDs. In those runs the GNN route added 3.000 µm of wire, of which 1.000 µm was on `vout` and 0.500 µm on `mirror`. It saved three vias, extracted 24 more capacitor elements and lost 0.111447 MHz of UGB. The extracted capacitor values actually sum to 13.767813 fF for the GNN route and 13.794239 fF for A*. The number of elements cannot establish an increase in total capacitance.

In `analog_aware`, an interlayer step on net $i$ costs $1+w_i(c_{\mathrm{via}}-1)$ before adjacency and symmetry penalties. Lowering the via cost therefore changes the trade-off between detours and layer changes. At the high-impedance output, a single-pole approximation gives $H(s)\approx g_m R_o/(1+sR_o C_{\mathrm{eff}})$. For $g_mR_o \gg 1$, setting $|H(j2\pi f_u)|=1$ gives $f_u \approx g_m/(2\pi C_{\mathrm{eff}})$. This explains why where capacitance lands can matter more to UGB than a global element count. The measured transfer functions also include distributed resistance and coupling, and the routes differ in more than one configuration parameter.

The live `ic-agent` session `1796990311293161366-798059-0` used `deepseek-v4.1-flash-1017` and the authenticated Virtuoso Bridge on `:56`. It read `autoroute_ab_metrics.json`, placed the six devices, extracted the pins, called `analog_route_layout` with `emit_skill=true`, loaded the router output unchanged, saved and reopened the layout, and ran the configured Calibre and matched Spectre flows. The [session receipts](evidence/smic55_autoroute_ab/live-receipts.json) index the successful tool calls.

| Physical attempt | Via cost | Crosstalk penalty | M1 / M2 costs | Wire (µm) | Vias | PEX R / C | UGB (MHz) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Iteration 1 | 1.2 | 3 | 0.0 / 0.15 | 104.169 | 48 | 877 / 338 | 50.122739 |
| Iteration 2 (selected) | 1.1 | 1 | 0 / 0 | 102.169 | 33 | 869 / 333 | 50.231318 |
| Iteration 3 | 1.1 | 3 | 0 / 0.03 | 103.169 | 35 | 862 / 339 | 50.086432 |

Iteration 2 was selected by checking whether UGB met the A* baseline, then minimizing extracted capacitor element count and breaking ties with UGB. The saved scratch layout was copied to the requested `basic_opamp_auto_pex_cal` cell through the authenticated Bridge. Fresh Calibre and Spectre runs on the requested cell reproduced the selected resistor and capacitor counts and the same UGB. The calibrated route still extracted more capacitor elements than A*.

The selected [router arguments](evidence/smic55_autoroute_ab/pex_cal-route-input.json) give the full geometry, net weights and order. The GNN sensitive-net list contains `mirror`, `vinp`, `vout`, `vinn` and `ibias`. The pair `vinp`/`vinn` retains the 2.5 symmetry penalty. No routing geometry was edited by hand.

## Three-way measurements

| Metric | `basic_opamp_auto_std` | `basic_opamp_auto_gnn` | `basic_opamp_auto_pex_cal` |
| --- | ---: | ---: | ---: |
| Routing mode | `standard_astar` | `analog_aware` | `analog_aware` |
| Via search cost | 1.0 | 4.0 | 1.1 |
| Automatically routed nets | 8/8 | 8/8 | 8/8 |
| Wirelength (µm) | 101.669 | 104.669 | 102.169 |
| Vias | 34 | 31 | 33 |
| Sensitive adjacencies, common evaluation | 3 | 2 | 2 |
| Reflected route mismatch (µm), common evaluation | 0.000 | 0.000 | 0.000 |
| Routing cost, common GNN weights | 819.289629 | 741.786301 | 803.903293 |
| Routing cost, common unit weights | 250.669350 | 243.094350 | 247.844350 |
| OA readback, shapes / vias | 77 / 34 | 80 / 31 | 79 / 33 |
| Calibre LVS | **CORRECT** | **CORRECT** | **CORRECT** |
| LVS matched ports / nets / devices | 6 / 8 / 6 | 6 / 8 / 6 | 6 / 8 / 6 |
| xRC exit codes for LVS DB / extraction / formatting | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| xRC resistor elements | 866 | 867 | 869 |
| xRC capacitor elements | 329 | 353 | 333 |
| Sum of extracted capacitor values (fF) | 13.794239 | 13.767813 | 13.758637 |
| Spectre DC/AC errors / warnings | 0 / 1 | 0 / 1 | 0 / 1 |
| Gain at 1 Hz (dB) | 39.176269 | 39.180156 | 39.175006 |
| UGB (MHz) | 50.192973 | 50.081526 | 50.231318 |
| Phase margin (°) | 80.348312 | 80.351416 | 80.346303 |
| Supply current (µA) | 77.517473 | 77.396310 | 77.559706 |
| Output DC (V) | 0.701819251 | 0.702649769 | 0.701739792 |

Common routing scores use identical GNN or unit net weights, M1/M2 weights of 0/0.15 and a fixed via factor of 4. These geometric scores differ from the configured search objective and from extracted capacitance. The common adjacency and symmetry evaluations use the same sensitive nets and reflection pair for all three routes. Each column is one layout under one TT setup.

[Full-precision metrics](evidence/smic55_autoroute_ab/metrics.json) · [Bode data](evidence/smic55_autoroute_ab/bode.csv) · [300-DPI figure](figures/fig7_smic55_autoroute_std_vs_gnn_pex.png)

## Verification and reproduction

Calibre `v2023.2_16.9` used the SMIC55 LVS rules and TYP xRC. The LVS reports match 4 NMOS and 2 PMOS with no unmatched devices, ports or nets. In the xRC flow, extraction requires a zero exit and a correct LVS database comparison. Formatting requires zero extraction exit. Each stage log records completion and Calibre reports a zero exit for the final stage. DRC was outside scope.

Spectre `23.1.0.242.isr1` used TT at 27 °C with VDD = 1.2 V, an external 1 pF load, VCM = 0.7 V and IBIAS = 40 µA. The AC sweep runs from 1 Hz to 10 GHz at 40 points per decade, with differential 0.5 V sources in antiphase. UGB is the first descending 0 dB crossing of $V_{\mathrm{out}}/(V_{\mathrm{inp}}-V_{\mathrm{inn}})$, interpolated in log frequency. Phase margin adds 180° to the unwrapped phase at this frequency. The duplicate scale warning comes from loading two sections that specify the same scale. The extracted capacitor count and sum exclude the external load.

| Evidence | Standard A* | GNN | PEX calibrated |
| --- | --- | --- | --- |
| OA reopen | [OA reopen](evidence/smic55_autoroute_ab/std-oa-readback.txt) | [OA reopen](evidence/smic55_autoroute_ab/gnn-oa-readback.txt) | [OA reopen](evidence/smic55_autoroute_ab/pex_cal-oa-readback.txt) |
| Route | [Route](evidence/smic55_autoroute_ab/std-route.json) | [Route](evidence/smic55_autoroute_ab/gnn-route.json) | [Route](evidence/smic55_autoroute_ab/pex_cal-route.json) |
| Calibre receipt | [Calibre receipt](evidence/smic55_autoroute_ab/std-calibre.json) | [Calibre receipt](evidence/smic55_autoroute_ab/gnn-calibre.json) | [Calibre receipt](evidence/smic55_autoroute_ab/pex_cal-calibre.json) |
| LVS report | [LVS report](evidence/smic55_autoroute_ab/std-calibre/lvs/lvs.report) | [LVS report](evidence/smic55_autoroute_ab/gnn-calibre/lvs/lvs.report) | [LVS report](evidence/smic55_autoroute_ab/pex_cal-calibre/lvs/lvs.report) |
| xRC stages | [xRC stages](evidence/smic55_autoroute_ab/std-calibre/xrc-log-tails.txt) | [xRC stages](evidence/smic55_autoroute_ab/gnn-calibre/xrc-log-tails.txt) | [xRC stages](evidence/smic55_autoroute_ab/pex_cal-calibre/xrc-log-tails.txt) |
| Spectre testbench | [Spectre testbench](evidence/smic55_autoroute_ab/std-spectre/input.scs) | [Spectre testbench](evidence/smic55_autoroute_ab/gnn-spectre/input.scs) | [Spectre testbench](evidence/smic55_autoroute_ab/pex_cal-spectre/input.scs) |
| Spectre log | [Spectre log](evidence/smic55_autoroute_ab/std-spectre/spectre.log) | [Spectre log](evidence/smic55_autoroute_ab/gnn-spectre/spectre.log) | [Spectre log](evidence/smic55_autoroute_ab/pex_cal-spectre/spectre.log) |

Remote artifacts on `RFRL39@10.161.120.118`

| Cell | OA layout | Calibre run | Spectre run |
| --- | --- | --- | --- |
| `basic_opamp_auto_std` | `/home/RFRL39/smic55_opamp_test/AnalogHarnessOpamp_G1hXDs0F/basic_opamp_auto_std/layout/layout.oa` | `/home/RFRL39/smic55_opamp_test/ic_agent_runs/calibre_basic_opamp_auto_std_1796989283498753101_788202_0` | `/home/RFRL39/smic55_opamp_test/batch2_autoroute/std-spectre` |
| `basic_opamp_auto_gnn` | `/home/RFRL39/smic55_opamp_test/AnalogHarnessOpamp_G1hXDs0F/basic_opamp_auto_gnn/layout/layout.oa` | `/home/RFRL39/smic55_opamp_test/ic_agent_runs/calibre_basic_opamp_auto_gnn_1796989283498923520_788203_0` | `/home/RFRL39/smic55_opamp_test/batch2_autoroute/gnn-spectre` |
| `basic_opamp_auto_pex_cal` | `/home/RFRL39/smic55_opamp_test/AnalogHarnessOpamp_G1hXDs0F/basic_opamp_auto_pex_cal/layout/layout.oa` | `/home/RFRL39/smic55_opamp_test/ic_agent_runs/calibre_basic_opamp_auto_pex_cal_1796991311740051355_815994_0` | `/home/RFRL39/smic55_opamp_test/batch3_pex_cal/pex_cal-spectre` |

Run `python3 docs/evidence/smic55_autoroute_ab/measure.py docs/evidence/smic55_autoroute_ab` to verify saved placement, LVS, xRC completion and matched PSF measurements and regenerate the Bode CSV. The [calibration helper](evidence/smic55_autoroute_ab/calibrate.py) reads the saved tool receipts and writes the unmodified generated SKILL and its save/readback wrapper.

The [protection evidence](evidence/smic55_autoroute_ab/pex-cal-protection.txt) confirms the file list and SHA-256 sums for all four protected cells and the unchanged process identities of `:55` and `:56` services. No service was restarted. The Linux [locked test](evidence/smic55_autoroute_ab/pex-cal-linux-test.log) passed all 65 tests with `RUSTFLAGS="-D warnings"`. The macOS [locked check](evidence/smic55_autoroute_ab/pex-cal-mac-check.log) passed. `Cargo.toml` and `Cargo.lock` retained their original SHA-256 digests.
