# SMIC55 six-transistor OTA closed loop

The saved `basic_opamp` layout passed Calibre LVS and produced a distributed Calibre xRC netlist. Both the OA-derived and extracted circuits passed the sizing thresholds under the same Spectre testbench conditions. Post-layout unity-gain bandwidth was 50.178761 MHz, down 1.05% from the native schematic run. The supply current and output bias differed by 0.026869 µA and 2.964538 mV, respectively.

## Native schematic and layout

Virtuoso ran on `RFRL39@10.161.120.118`, display `:56`, CIW PID `729392`. The test project's `cds.lib` gained the IC231 definitions for `basic` and `analogLib`. The running CIW refreshed the table and resolved both libraries.

| Object | Exact path |
| --- | --- |
| Library | `/home/RFRL39/smic55_opamp_test/AnalogHarnessOpamp_G1hXDs0F` |
| Schematic | `AnalogHarnessOpamp_G1hXDs0F / basic_opamp / schematic` · `basic_opamp/schematic/sch.oa` |
| Layout | `AnalogHarnessOpamp_G1hXDs0F / basic_opamp / layout` · `basic_opamp/layout/layout.oa` |
| CLI session | `1796976346677482054-740221-0`, observation 1 |
| Native Spectre run | `/home/RFRL39/smic55_opamp_test/basic-opamp.G1hXDs0F/native-oa` |
| Isolated Calibre and post-layout run | `/home/RFRL39/smic55_opamp_test/calibre_ota_pex_run` |

`size_opamp(native_oa=true, max_trials=8)` returned `ok: true` and `termination: criteria_met` on Trial 4. The constraints were ≥38 dB gain, ≥50 MHz UGB, ≤120 µA supply current, and 0.50–0.85 V output bias. Schematic Check and Save reported zero errors and warnings. The read-only reopen verified six MOSFETs, 24 device-terminal connections, six ports, and the CDF dimensions. OCEAN regenerated the Spectre netlist with six components and zero netlisting errors or warnings. [Sizing receipt](evidence/smic55_opamp_pex/sizing-receipt.json) · [OA-generated core netlist](evidence/smic55_opamp_pex/pre/oa-core.scs)

| Instance | SMIC55 PCell | `fw` (µm) | `l` (µm) | Fingers | `m` |
| --- | --- | ---: | ---: | ---: | ---: |
| MN1 | `n12ll` | 19.685 | 0.910 | 1 | 1 |
| MN2 | `n12ll` | 19.685 | 0.910 | 1 | 1 |
| MP1 | `p12ll` | 21.870 | 0.910 | 1 | 1 |
| MP2 | `p12ll` | 21.870 | 0.910 | 1 | 1 |
| MNTAIL | `n12ll` | 8.000 | 0.500 | 1 | 1 |
| MNREF | `n12ll` | 8.000 | 0.500 | 1 | 1 |

Each pair uses reflected placement about x = 0. The top row is the PMOS mirror in a shared N-well with a `vdd` tap, the middle row is the NMOS differential pair, and the bottom row is the tail/reference mirror above a `vss` substrate tap. Routes use M1, M2, and `M2_M1` vias at coordinates read from transformed PCell pin shapes. The read-only layout reopen found six instances, 41 top-level shapes, 28 vias, and all six external labels and OA terminals. The routed nets are `vinp`, `vinn`, `ibias`, `vout`, `mirror`, `tail`, `vdd`, and `vss`. [OA layout readback](evidence/smic55_opamp_pex/layout-readback.txt) · [Pin and route coordinates](evidence/smic55_opamp_pex/layout-routing.txt) · [Native Virtuoso screenshot](figures/fig5_smic55_ota_layout.png)

## Calibre LVS and xRC

XStream exported `basic_opamp.gds` with `smic55llrf_121825.layermap` and reported zero errors and warnings. The source CDL uses the saved schematic's terminal connectivity and exact CDF dimensions. Calibre `v2023.2_16.9` compared the layout against that CDL using `SMIC_CalLVS_55LGLLULPRF_09121825_V1.16_2.lvs`. The report is **CORRECT** with 6 matched ports, 8 matched nets, 4 matched `n12ll` and 2 matched `p12ll` devices. The comparison filter removes one extracted well-to-substrate diode from the LVS device counts. The LVS invocation exited 0 and reported zero ERC results. [Source CDL](evidence/smic55_opamp_pex/source.cdl) · [LVS report](evidence/smic55_opamp_pex/lvs.rep) · [LVS runset](evidence/smic55_opamp_pex/lvs.svrf)

The XRC run used the foundry PEX wrapper with the TYP `rules.S`, `rules.R`, and `rules.C`. In the run-local wrapper I selected `MASK SVDB DIRECTORY "svdb" XRC QUERY` to generate an xRC-compatible database. The PHDB/LVS comparison was also `CORRECT`. Extraction used `calibre -xrc -pdb -rcc` followed by `calibre -xrc -fmt -all`. The formatter requires the extracted SPICE layout netlist at `svdb/basic_opamp.sp`. A clean replay exited 0 at all three stages and reproduced all three formatted netlist files byte-for-byte after excluding their generation timestamps.

The Spectre-format output contains **788 resistors and 192 capacitors**. The parasitic model include contains 788 resistors and 7 capacitors, and the instance include contains 185 capacitors. The extracted top subcircuit has six MOSFETs and the foundry-recognized well-to-substrate diode. The xRC logs had zero errors and emitted PDK layer-alias/ground-layer warnings, along with a deprecation warning for the Spectre format directive. [PEX runset](evidence/smic55_opamp_pex/pex/pex.svrf) · [PEX netlist](evidence/smic55_opamp_pex/pex/basic_opamp.pex.scs) · [Parasitic model](evidence/smic55_opamp_pex/pex/basic_opamp.pex.scs.pex) · [Parasitic instances](evidence/smic55_opamp_pex/pex/basic_opamp.pex.scs.basic_opamp.pxi) · [xRC exit statuses](evidence/smic55_opamp_pex/pex/exit-status.txt)

## Spectre DC and open-loop AC

Spectre `23.1.0.242.isr1` ran TT at 27 °C with 1.2 V supply, 1 pF load, 0.7 V input common mode, and 40 µA reference bias. The two anti-phase AC sources were 0.5 V each, with the same 1 Hz–10 GHz sweep at 40 points per decade. The post-layout harness instantiates the unedited xRC subcircuit using its emitted pin order `vss vdd ibias vout vinp vinn`. It also loads the foundry's `dio_tt` section for `parasitic_nwd`. Spectre issued one duplicate-scale warning because both `tt` and `dio_tt` specify the same 0.9 value. The xRC formatter reports 25 °C as its nominal circuit temperature. Both Spectre runs used 27 °C.

| Metric | Pre-layout, native OA | Post-layout, Calibre xRC | Post − pre |
| --- | ---: | ---: | ---: |
| Gain at 1 Hz (dB) | 39.158368 | 39.172045 | +0.013677 |
| UGB (MHz) | 50.712640 | 50.178761 | −0.533879 |
| Phase margin (°) | 80.944467 | 80.377617 | −0.566850 |
| Supply current (µA) | 77.537069 | 77.563937 | +0.026869 |
| Output DC voltage (V) | 0.699406364 | 0.702370902 | +0.002964538 |
| Extracted resistors | 0 | 788 | +788 |
| Extracted capacitors | 0 | 192 | +192 |
| Spectre errors | 0 | 0 | 0 |

The direct sizing Trial 4 netlist measured 39.169967 dB, 50.369329 MHz, and 80.632599°. The native OA netlist includes CDF-generated device parameters beyond W/L, including junction area and perimeter. The table and figure use the regenerated native OA netlist as the pre-layout reference.

Gain and phase use the complex transfer `H = Vout / (Vinp − Vinn)`. The 0 dB crossing is interpolated in log frequency with unwrapped phase. Phase margin equals 180° plus the phase at the crossing. The external 1 pF load is common to both simulations and excluded from the PEX capacitor count. [Full-precision metrics](evidence/smic55_opamp_pex/metrics.json) · [401-point Bode data](evidence/smic55_opamp_pex/bode.csv) · [Pre-layout Spectre log](evidence/smic55_opamp_pex/pre/spectre.log) · [Post-layout Spectre log](evidence/smic55_opamp_pex/post/spectre.log) · [300-DPI comparison figure](figures/fig6_smic55_ota_pre_post_pex.png)

## Audit evidence

The on-host run contains the native OA files, original GDS and Calibre outputs, and raw PSF. The `pex_replay` subdirectory contains the clean xRC replay. The repository archive contains the sizing receipt, layout readbacks, LVS report, testbench inputs, PEX netlist, raw Spectre sweeps, and scripts for regenerating the metrics and figure. Run `python3 measure.py . > metrics.json` in the evidence directory to recompute the comparison.

The recorded `:55` Xvnc and CIW PIDs and the `8765` and `6080` service PIDs matched their initial values. Both HTTP endpoints returned 200. The three read-only checksums for `inv_fix_KMHIBp/layout` matched the previously archived baseline. All remote writes used the isolated SMIC55 OTA workspace. [Checksums and service verification](evidence/smic55_opamp_pex/remote-verification.txt)
