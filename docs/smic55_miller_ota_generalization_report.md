# SMIC55 two-stage Miller OTA generalization

The generic tool chain completed a design-to-PEX run on the new `miller_ota_2stage` topology. Pre-layout Spectre met all four electrical targets. Calibre matched the entire OA layout. The initial extraction shifted the open-loop DC output from 0.601040 V to 1.086508 V. A separate PEX-feedback layout recovered 75.91 dB gain, 25.51 MHz unity-gain bandwidth, 58.79° phase margin, and a 0.598360 V DC output in Spectre.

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

The three comparison runs used Spectre 23.1.0.242.isr1 at TT, 27 °C, 1.2 V supply, 0.7 V input common-mode, 40 µA bias, and 1 pF load. Differential AC excitation was 1 V and the sweep had 401 points from 1 Hz to 10 GHz. Gain is `20 log10 |Vout/(Vinp−Vinn)|`. Unity gain is the first descending 0 dB crossing interpolated on the log-frequency axis. Phase margin is 180° plus the unwrapped phase at that crossing. Supply current includes the bias branch. The archived decks have identical stimulus and analysis statements and use the same MOM model section.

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

## PEX-feedback diagnosis

The protected layout was re-simulated with additional hierarchical saves. The instrumented xRC run exactly reproduced the archived output, **+485.467796 mV** relative to the schematic. Voltages below are measured at the extracted device terminals or named ports.

| Node (mV) | Pre-layout | Post-layout before fix | Post-layout after PEX-feedback fix |
| --- | ---: | ---: | ---: |
| VDD port | 1200.000000 | 1200.000000 | 1200.000000 |
| VSS port | 0.000000 | 0.000000 | 0.000000 |
| MP1 source | 1200.000000 | 1198.413491 | 1199.877728 |
| MP2 source | 1200.000000 | 1198.147113 | 1199.753229 |
| MP3 source | 1200.000000 | 1197.660482 | 1199.227511 |
| MNREF source | 0.000000 | 1.487352 | 1.039621 |
| MN3 source | 0.000000 | 4.007153 | 3.301995 |
| Bias port | 549.768324 | 564.833774 | 564.377753 |
| MN3 gate | 549.768324 | 564.540095 | 564.125455 |
| MP2 gate (mirror) | 699.621757 | 696.587861 | 697.773734 |
| MP3 gate (out1) | 699.620101 | 680.065490 | 702.661274 |
| Vout port | 601.039951 | 1086.507747 | 598.360440 |

In the PMOS mirror, `VSG = VS − VG`. The extracted VDD drop at MP1 was 1.586509 mV and at MP2 it was 1.852887 mV, a **0.266378 mV** source imbalance. Including the gate potentials, `VSG(MP2) − VSG(MP1) = -0.252500 mV`. The first-stage node satisfies `I_MP2 = I_MN2` at DC, up to leakage. Reducing MP2's source-to-gate voltage reduces its sourced current at fixed drain voltage, and the high-impedance node falls to restore balance. The measured `out1` drop at MP3's gate was 19.554611 mV. The lower gate voltage increased MP3's drive. The output rose until MP3 and MN3 balanced at about 81.200 µA. Spectre reported MP3 in the linear region, with `VSD = 106.486735 mV` and `|VDSAT| = 140.280233 mV`. Its drain conductance rose to 324.107 µS, reducing the second-stage gain, approximately `−gm_MP3 / (gds_MP3 + gds_MN3)`.

VSS also shifted current balance. MN3's source was 2.519800 mV above MNREF's source, and MN3's gate was 0.293679 mV below the bias port. The controlled runs modified copies of the extracted decks and retained the original sources and topology. Reducing the VDD network resistance accounts for the largest isolated DC change. The two rail effects interact through the transistor operating points.

| Diagnostic run | DC Vout (V) | Gain at 1 Hz (dB) | UGB (MHz) |
| --- | ---: | ---: | ---: |
| Baseline xRC | 1.086508 | 48.522044 | 10.266327 |
| VDD resistance × 10⁻⁵ | 0.445326 | 74.905137 | 13.829747 |
| VSS resistance × 10⁻⁵ | 1.077951 | 50.421572 | 10.796140 |
| VDD and VSS resistance × 10⁻⁵ | 0.301080 | 73.070251 | 13.724511 |
| Bias resistance × 10⁻⁵ | 1.086056 | 48.631960 | 10.293460 |
| All signal and supply resistance × 10⁻⁵ | 0.536644 | 75.051299 | 13.754471 |
| All resistance × 10⁻⁵ and schematic MOS parameters | 0.601052 | 75.110442 | 13.834207 |
| Same as previous, with extracted out1–vout coupling removed | 0.601052 | 75.110441 | 26.727747 |

The extracted `out1`–`vout` coupling totaled 1982.552 fF in addition to the approximately 1.99 pF intentional MOM model. The final two diagnostic rows isolate the bandwidth penalty of that extracted coupling with DC held at the same operating point. For Miller compensation, `f_u ≈ gm,input / (2π C_comp,eff)` when the dominant-pole approximation holds. Here, Spectre directly showed the bandwidth recovery when the extra coupling was removed in the diagnostic deck.

[Instrumented baseline DC](evidence/smic55_miller_ota_pex_fix/diagnosis/baseline-bias.dc) · [Diagnostic results](evidence/smic55_miller_ota_pex_fix/diagnosis/metrics.json) · [Diagnostic runner](evidence/smic55_miller_ota_pex_fix/diagnosis/diagnose.py)

## Candidate and verified results

The new `miller_ota_2stage_pex_fix` cell uses 0.200 µm autorouted M1/M2 metal, up from 0.180 µm, and relocates the VDD and VSS ports closer to the corresponding device branches. The VDD source imbalance `VS(MP1) − VS(MP2)` fell from 0.266378 to 0.124499 mV. The MN3-to-MNREF VSS source difference fell from 2.519800 to 2.262374 mV. The capacitor retains its 40 µm finger length, M1–M4 stack and PDK model, with 72 fingers. In the candidate, the extracted `out1`–`vout` coupling is 1053.595 fF. The first candidate with the original MP3 width reached 25.486 MHz but biased at 0.345285 V. A width trial changed the routed source imbalance of the input pair and biased the output at 0.066727 V. Further PEX sizing sweeps bracketed the operating point by adjusting effective strength through the channel length. The final MP3 W/L is **63.300/0.445 µm** and MN3 W/L is **16.000/0.500 µm**. Final sizing was applied to both OA placement and the source CDL before repeating routing and extraction. MP3 returned to saturation with `VSD = 597.039 mV` and `|VDSAT| = 122.146 mV`. Its drain conductance fell to 11.255 µS.

The final OA route used `virtuoso_extract_pins` and `analog_route_layout(mode="analog_aware", emit_skill=true)` with the GNN constraints. The emitted SKILL routed all 9 nets, with 439.830 µm of wire, 56 vias, and 0.000 µm of input-route symmetry mismatch. The PDK-configured `run_calibre_flow` returned LVS `CORRECT` on both layouts, with 6 ports, 9 nets, 5 NMOS, 3 PMOS, and 1 MOM capacitor. Both runs completed xRC database construction, R/C extraction, and Spectre netlist formatting with exit codes `0 / 0 / 0`. The candidate logged 379 extraction warnings and 378 formatter warnings, with zero xRC errors. The rows below use the full, unedited xRC output for both post-layout simulations.

| Metric | Pre-layout | Post-layout before fix | Post-layout after PEX-feedback fix |
| --- | ---: | ---: | ---: |
| Gain at 1 Hz (dB) | 75.110417 | 48.522044 | 75.910866 |
| Unity-gain bandwidth (MHz) | 26.811694 | 10.266327 | 25.506916 |
| Phase margin (°) | 57.759690 | 68.474012 | 58.791401 |
| Supply current (µA) | 158.924360 | 158.896259 | 156.065926 |
| DC output (V) | 0.601040 | 1.086508 | 0.598360 |
| Extracted resistor elements | 0 | 5,641 | 3,718 |
| Extracted capacitor elements | 0 | 1,702 | 1,346 |
| Spectre errors | 0 | 0 | 0 |

Targets for the fixed extraction were at least 65 dB gain, 20 MHz UGB, and 55° phase margin, with 0.45–0.75 V DC output and zero Spectre errors.

[Candidate CDL](evidence/smic55_miller_ota_pex_fix/source.cdl) · [OA readback](evidence/smic55_miller_ota_pex_fix/oa-readback.txt) · [Candidate Calibre receipt](evidence/smic55_miller_ota_pex_fix/calibre.json) · [Candidate LVS report](evidence/smic55_miller_ota_pex_fix/calibre/lvs.report) · [Candidate xRC stage logs](evidence/smic55_miller_ota_pex_fix/calibre/xrc-log-tails.txt) · [Candidate Spectre log](evidence/smic55_miller_ota_pex_fix/post/spectre.log) · [Bode CSV](evidence/smic55_miller_ota/bode.csv)

![Three Spectre Bode responses and gain, bandwidth, phase margin, and DC output at 300 dpi](figures/fig9_smic55_miller_ota_pex.png)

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

The candidate is in `/home/RFRL39/smic55_opamp_test/AnalogHarnessOpamp_G1hXDs0F/miller_ota_2stage_pex_fix/layout`, with its source and post-layout simulations under `/home/RFRL39/smic55_opamp_test/miller_ota_2stage_pex_fix`. The final Calibre artifacts are under `/home/RFRL39/smic55_opamp_test/ic_agent_runs/calibre_miller_ota_2stage_pex_fix_1796994653836132283_861120_0`.

The initial generalization run passed all 66 Linux Rust tests with `RUSTFLAGS="-D warnings" cargo test --locked` and passed the macOS warnings-as-errors compile check. The PEX-feedback run reused the existing binary and changed the layout, simulation evidence, report, and figure only. Before/after SHA-256 manifests matched for the inverter, the single-stage OTA cells, and the protected Miller OTA. The monitored `:55` process IDs and names matched. All three wall-clock start times shifted together by 108 seconds across the host connectivity interruption. The host reported a boot session dating to December 5. [Protection check](evidence/smic55_miller_ota_pex_fix/protection.txt)

Rebuild Fig. 9 from the archived sweeps with `python3 docs/evidence/smic55_miller_ota/plot_bode.py docs/figures/fig9_smic55_miller_ota_pex.png`. The script checks stimulus, recorded metrics, and component counts for both extracted decks.
