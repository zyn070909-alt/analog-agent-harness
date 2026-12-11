# SMIC55 two-stage Miller OTA generalization

The generic tool chain completed a design-to-PEX run on the new `miller_ota_2stage` topology. Pre-layout Spectre met all four electrical targets. Calibre matched the entire OA layout. Post-layout Spectre completed with zero errors and showed a 26.59 dB gain loss, a 16.55 MHz bandwidth loss, and a 0.4855 V rise in the DC output.

## Design and testbench

The input stage uses `MN1/MN2` with `MP1/MP2` as its active-load mirror and `MNTAIL/MNREF` as its bias mirror. `MP3` is the second-stage common-source device, with `MN3` as its current-sink load. The on-chip two-terminal MOM connects the first-stage output `out1` to `vout`. The final cell has no external compensation elements, no nulling resistor, and no `out1` port.

| Instance | PDK model | Width (µm) | Length (µm) | Fingers | Multiplier |
|---|---|---:|---:|---:|---:|
| MN1, MN2 | `n12ll` | 19.685 | 0.910 | 1 | 1 |
| MP1, MP2 | `p12ll` | 21.870 | 0.910 | 1 | 1 |
| MNTAIL, MNREF | `n12ll` | 8.000 | 0.500 | 1 | 1 |
| MP3 | `p12ll` | 63.300 | 0.500 | 1 | 1 |
| MN3 | `n12ll` | 16.000 | 0.500 | 1 | 1 |

The `smic55llrf_121825/mom_2t_ckt` PCell uses a 40 µm finger length, 135 fingers, M1–M4, multiplier 1, and the PCell's `None` guard-ring setting. Its `mom_tt` model gives approximately 1.99 pF at nominal bias. The separate qualification cell passed Calibre LVS and all three xRC stages using the PDK model interface. The xRC netlist preserves the intentional MOM instance, with its nominal capacitance supplied by the foundry model. The parasitic counts below exclude that intentional instance.

Both simulations used Spectre 23.1.0.242.isr1 at TT, 27 °C, 1.2 V supply, 0.7 V input common-mode, 40 µA bias, and 1 pF load. Differential AC excitation was 1 V and the sweep had 401 points from 1 Hz to 10 GHz. Gain is `20 log10 |Vout/(Vinp−Vinn)|`. Unity gain is the first descending 0 dB crossing interpolated on the log-frequency axis. Phase margin is 180° plus the unwrapped phase at that crossing. Supply current includes the bias branch. The two archived decks have identical stimulus and analysis statements and use the same MOM model section.

[Source CDL](evidence/smic55_miller_ota/source.cdl) · [PCell inspection](evidence/smic55_miller_ota/pcell-inspection.txt) · [MOM qualification receipt](evidence/smic55_miller_ota/mom-qual-retry.json) · [Pre-layout deck](evidence/smic55_miller_ota/pre/input.scs) · [Post-layout deck](evidence/smic55_miller_ota/post/input.scs)

## GNN and OA routing

`gnn_analyze_netlist` detected 8 MOSFETs, 9 nets, and 3 symmetry device pairs. The MOS graph does not model the passive MOM instance. The final route consumed the generated hints at full precision.

| Device pair | Detected role | Cosine similarity | Symmetric nets |
|---|---|---:|---|
| MN1 / MN2 | Differential pair | 0.999982434760 | vinn / vinp |
| MP1 / MP2 | Current mirror | 0.999939144985 | — |
| MNTAIL / MNREF | Current mirror | 0.999412560307 | — |

| Net | Router weight | Sensitive |
|---|---:|---|
| mirror | 4.694758607808 | Yes |
| out1 | 4.694602089398 | Yes |
| ibias | 4.694559126089 | Yes |
| vinp | 4.256274100202 | Yes |
| vinn | 4.256115473454 | Yes |
| vout | 4.053742943437 | Yes |
| tail | 2.582785556657 | No |
| vdd | 1.0 | No |
| vss | 1.0 | No |

The three matched pairs were placed at mirrored gate coordinates about `x = 0`. `virtuoso_extract_pins` returned 53 transformed pin shapes from nine PCells. The SMIC55 router had required MOS terminal names even for access on M1. The generic correction lets named M1 pins retain their actual OA terminal names, including the MOM terminals. The first LVS run found a short at the MOM's M2 edge because OA advertised its terminal bars only on M1. The final router input also reserves the two same-net M2 bars visible in the PCell geometry and keeps M1/M2 routes outside the interior fingers. The emitted routing SKILL was applied unchanged through the authenticated Bridge on `:56`. It routed 9/9 nets with 443.599 µm of wire, 51 vias, and 0.000 µm measured input-route symmetry mismatch. Independent OA readback found 9 instances, 9 nets, 6 ports, 117 shapes, and 51 vias.

[Full GNN receipt](evidence/smic55_miller_ota/gnn.json) · [OA pins](evidence/smic55_miller_ota/pins.json) · [Router input](evidence/smic55_miller_ota/route-input.json) · [Router receipt](evidence/smic55_miller_ota/route.json) · [Router-generated SKILL](evidence/smic55_miller_ota/generated.il) · [Saved OA readback](evidence/smic55_miller_ota/oa-readback.txt)

![Native Virtuoso layout on display 56](figures/fig8_smic55_miller_ota_layout.png)

## Calibre and Spectre results

`run_calibre_flow` used the existing `ic_agent_pdk.json`. Calibre LVS reported `CORRECT` and matched 6 ports, 9 nets, 5 NMOS, 3 PMOS, and 1 MOM capacitor. The LVS comparison filtered 2 parasitic well diodes, which remain in the PEX netlist. The xRC LVS database, R/C extraction, and Spectre netlist formatter each exited 0. The formatter reported 378 warnings and zero errors in both the isolated MOM qualification and the full OTA run. Warning text includes undefined PDK layer references. The run establishes connectivity and extraction at the configured corner. It does not establish DRC, PVT, or mismatch signoff.

| Metric | Pre-layout | Post-layout xRC | Pre-layout target |
|---|---:|---:|---:|
| Gain at 1 Hz (dB) | 75.110417 | 48.522044 | ≥ 60 |
| Unity-gain bandwidth (MHz) | 26.811694 | 10.266327 | ≥ 20 |
| Phase margin (°) | 57.759690 | 68.474012 | ≥ 55 |
| Supply current (µA) | 158.924360 | 158.896259 | — |
| DC output (V) | 0.601040 | 1.086508 | 0.45–0.75 |
| Extracted resistor elements | 0 | 5,641 | — |
| Extracted capacitor elements | 0 | 1,702 | — |
| Spectre errors | 0 | 0 | 0 |

The post-layout output moved toward the positive rail at the same input bias. Its AC gain and phase therefore describe the extracted circuit at a different DC operating point. The higher phase margin occurred at the lower unity-gain frequency. These two runs do not isolate the contributions of interconnect resistance, extracted capacitance, and layout-dependent device parameters.

[Calibre receipt](evidence/smic55_miller_ota/calibre.json) · [LVS report](evidence/smic55_miller_ota/calibre/full-lvs.report) · [xRC stage logs](evidence/smic55_miller_ota/calibre/xrc-log-tails.txt) · [Pre-layout Spectre log](evidence/smic55_miller_ota/pre/spectre.log) · [Post-layout Spectre log](evidence/smic55_miller_ota/post/spectre.log) · [Bode CSV](evidence/smic55_miller_ota/bode.csv)

![Measured pre/post Spectre Bode curves at 300 dpi](figures/fig9_smic55_miller_ota_pex.png)

## Remote evidence and verification

Host `RFRL39@10.161.120.118`, Virtuoso `DISPLAY=:56`.

| Artifact | Path |
|---|---|
| Project, PDK configuration | `/home/RFRL39/smic55_opamp_test/ic_agent_pdk.json` |
| Source CDL | `/home/RFRL39/smic55_opamp_test/miller_ota_2stage/source.cdl` |
| Native OA layout | `/home/RFRL39/smic55_opamp_test/AnalogHarnessOpamp_G1hXDs0F/miller_ota_2stage/layout/layout.oa` |
| MOM qualification run | `/home/RFRL39/smic55_opamp_test/ic_agent_runs/calibre_miller_ota_2stage_mom_qual_1796993110076754634_832020_0` |
| Full Calibre run | `/home/RFRL39/smic55_opamp_test/ic_agent_runs/calibre_miller_ota_2stage_1796993406409158790_842515_0` |
| Extracted Spectre subcircuit | `/home/RFRL39/smic55_opamp_test/ic_agent_runs/calibre_miller_ota_2stage_1796993406409158790_842515_0/pex/miller_ota_2stage.pex.scs` |
| Pre-layout simulation | `/home/RFRL39/smic55_opamp_test/miller_ota_2stage/pre` |
| Post-layout simulation | `/home/RFRL39/smic55_opamp_test/miller_ota_2stage/post` |

Before/after SHA-256 manifests match for all 28 files checked under the protected inverter and `basic_opamp` / `basic_opamp_auto_*` cells. The monitored `:55` Xvnc, Virtuoso, and ic-agent process IDs and start times match. Work used the existing `:56` session and the feature checkout. Linux passed all 66 Rust tests with `RUSTFLAGS="-D warnings" cargo test --locked`, and macOS passed the warnings-as-errors compile check. The full macOS suite also has host-specific failures at the parent commit. Both Cargo files retained their original Git blob hashes.

Rebuild the figure from the archived PSF sweeps with `python3 docs/evidence/smic55_miller_ota/plot_bode.py docs/figures/fig9_smic55_miller_ota_pex.png`. The plotter checks identical testbench statements, the recorded DC/AC metrics, and parasitic counts across all three extracted netlist files before plotting.
