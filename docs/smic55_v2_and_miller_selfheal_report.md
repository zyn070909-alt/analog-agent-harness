# SMIC55 live toolchain and Miller OTA self-healing

The verification ran on `zyn@10.161.120.118` from `/home/project/SMIC55LL_1P6M_2TM/ZYN`, with the Linux binary built from `feat/rust-ic-agent-stage3` at `6e7de336bfbea982cc2632dff5ed65c7f8ff18a8`. A dedicated Virtuoso CIW used display `:56`, with the VNC listener restricted to loopback. The project configuration already pointed to the restored `smic55llrf_121825` OA library, `l0055ll_v1p16_spe.lib`, and SMIC55 Calibre LVS and xRC rules.

## 6T OTA live verification

The six-transistor OTA uses an NMOS differential pair, a PMOS mirror load, and an NMOS bias mirror. The testbench used Spectre 23.1.0.242.isr1, TT, 27 °C, 1.2 V, 0.7 V input common mode, 40 µA reference current, and 1 pF load. The optimizer's initial sizing, taken from the earlier SMIC55 verification, passed in one live trial. W/L in µm was 19.685/0.910 for the input pair, 21.870/0.910 for the load pair, and 8.000/0.500 for both bias devices.

| Measurement | Target | Schematic | Extracted |
| --- | ---: | ---: | ---: |
| Gain at 1 Hz (dB) | ≥ 38 | 39.169967 | 39.160927 |
| Unity-gain bandwidth (MHz) | ≥ 50 | 50.369329 | 50.228580 |
| Phase margin (°) | ≥ 60 | 80.632599 | 80.322935 |
| Supply current (µA) | ≤ 120 | 77.669096 | 77.518790 |
| DC output (V) | 0.50–0.85 | 0.699614 | 0.689127 |
| Spectre errors | 0 | 0 | 0 |

The trained three-layer GNN supplied routing hints. The placer mirrored all three device pairs and wrote generated SKILL, which the authenticated Bridge applied to `AnalogHarnessOpamp_G1hXDs0F/basic_opamp_v2_live/layout`. Routing used the transformed OA pin boxes and candidate CDL connectivity. The analog-aware router routed 8/8 nets with 124.414 µm of wire and 31 vias. The Bridge applied the generated route. Calibre LVS returned `CORRECT`, and the database, extraction, and netlist-format stages all exited 0. Independent counting across the three extracted netlist files found 868 resistors and 372 capacitors. The extracted Spectre run logged one warning.

| Live tool | Session ID |
| --- | --- |
| `optimize_circuit_params` | `1797126630408312172-255445-0` |
| `gnn_analyze_netlist` | `1797126654120238785-255763-0` |
| `analog_place_layout` | `1797126654870314652-255767-0` |
| Bridge application of placement | `1797126655601076742-255771-0` |
| `virtuoso_extract_pins` | `1797126661656496208-255876-0` |
| `analog_route_layout` | `1797126662605017643-255951-0` |
| Bridge application of routing | `1797126663390922081-255955-0` |
| `run_calibre_flow` | `1797126664410761068-256033-0` |
| `run_spectre_sim` | `1797126702378496776-256909-0` |

The deterministic tool receipts, complete inputs, placement and routing receipts, and independent recomputation are under `ic_agent_runs/smic55_stage3_live_1797126538`. The LVS and xRC reports are under `ic_agent_runs/calibre_basic_opamp_v2_live_1797126664426982373_256033_0`. Extracted Spectre PSF and log are under `ic_agent_runs/spectre_sim_1797126702394687519_256909_0`. All run paths are relative to the SMIC55 project.

## Unattended two-stage Miller OTA

The baseline has eight MOSFETs and one intentional on-chip `mom_2t_ckt`. Its extracted netlist, source CDL, testbench, ASCII PSF, and Calibre reports were staged under `ic_agent_runs/smic55_miller_selfheal_base`. The original OA cell remained protected.

Gain was recomputed as `20 log10(|Vout / (Vinp - Vinn)|)` at 1 Hz. Unity-gain bandwidth and phase margin came from the first descending 0 dB crossing using log-frequency interpolation and unwrapped phase. DC output and supply current came from the ASCII DC operating point.

Miller session `1797126724280590743-257402-0` used `deepseek-v4.1-flash-1017` with a 60-step limit and a 300,000-byte context budget. Observation 12 diagnosed the broken output bias. Observation 14 simulated the unchanged baseline extraction with additional device-terminal saves and reproduced its DC and AC results. From that ASCII DC file, MP1 and MP2 sources measured 1.198413491 V and 1.198147113 V, a 0.266378 mV difference. Their measured `VSG = VS − VG` differed by 0.252500 mV, with MP2 lower. The MN3 source was 2.519800 mV above MNREF's source. The instrumented run is under `ic_agent_runs/spectre_sim_1797126813023594319_257402_0`.

The first turn reached 60 model steps and 74 tool calls. The optimizer and schematic simulations ran, and the GNN and placer generated candidate artifacts. The Bridge failed to apply the initial placements. The task CIW log identified `Unknown PCell parameter lf for mom_2t_ckt`. The model retried with the simulator parameter name because the pin receipt exposed geometry alone and the Bridge load error omitted the inner CIW diagnostic. The first turn reached its step limit before extracting any candidate.

The Rust change adds optional read-only PCell parameter metadata to `virtuoso_extract_pins`. A live smoke probe against the original MOM returned `lr` as a float, `nf = 135`, `bm = 1`, `tm = 4`, and `ground` as the string `None`. The probe used session `1797127686350397159-276188-0`. Existing pin extraction calls preserve their prior output format. Linux `RUSTFLAGS="-D warnings" cargo test --locked` passed 110 tests with zero warnings or failures after the change.

Clean retry session `1797127687523562986-276404-0` used the same model and limits, with a fresh session and work directory. It read the PCell metadata in observation 13. The CLI then ended with `model_error` after 16 model steps and 34 tool calls, reporting a failed model request. The recorded error does not distinguish an endpoint timeout from another transport failure. The retry stopped during schematic simulation, before placement, routing, or candidate extraction. Both turns ran without external manual layout repair.

| Measurement | Extracted target | Broken extraction | Retry schematic trial |
| --- | ---: | ---: | ---: |
| Gain at 1 Hz (dB) | ≥ 65 | 48.522044 | 31.577848 |
| Unity-gain bandwidth (MHz) | ≥ 20 | 10.266327 | 6.137258 |
| Phase margin (°) | ≥ 50 | 68.474012 | 70.619894 |
| DC output (V) | 0.45–0.75 | 1.086508 | 0.018152 |
| Supply current (µA) | | 158.896259 | 101.812422 |
| Extracted resistors / capacitors | | 5,641 / 1,702 | — |
| Calibre LVS | CORRECT | CORRECT | — |
| Spectre errors | 0 | 0 | 0 |

The retry schematic trial is observation 34, under `ic_agent_runs/spectre_sim_1797127985883509180_276404_3`. No unattended Miller candidate reached LVS, xRC, or post-layout Spectre, so the requested extracted targets remain unverified. Both ordered traces, observations, stderr logs, and the independent summary are under `ic_agent_runs/smic55_stage3_live_1797126538`.

## Integrity and service checks

Linux executed all Rust builds and tests as `zyn`. `Cargo.toml` and `Cargo.lock` matched their starting versions byte for byte. The final checks received RFB banners from all five team VNC ports `5911–5915` and `:55` on port `5955`. The workbench and noVNC endpoints on `8765` and `6080` returned HTTP 200. The SMIC110 CIW, Web, noVNC, and Xvnc process IDs matched their baseline values. The task's `:56` CIW passed a fresh Bridge probe and was left running on loopback only.

The SHA-256 manifest matched all three protected inverter files. The inverter's `layout.oa` SHA-256 was `387c157882ad852a070b7bd39226253d50897ccd9c5c4057312314e6b118cf9d`. Existing SMIC55 baseline OA files matched the archived SHA-256 manifest, and the staged Miller baseline matched its pre-run manifest. The run directory contains the health and checksum receipts.
