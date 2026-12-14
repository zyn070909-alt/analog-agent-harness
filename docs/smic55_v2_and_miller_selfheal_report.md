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

## Reliability fixes and fresh unattended rerun

The model client retries transport failures, timeouts, incomplete response bodies, and HTTP 5xx responses up to three times with 200, 400, and 800 ms backoff. It returns HTTP 4xx errors immediately. The Bridge preserves authenticated CIW error text. For a failed SKILL evaluation, it also reads new error lines from the selected CIW log when available. A live test loaded a SKILL file that raised a deliberate error and returned both the inner diagnostic and the outer load failure in the tool observation. That test created no OA cellview.

Linux `RUSTFLAGS="-D warnings" cargo test --locked` passed all 113 tests as `zyn`, and the debug build completed with the same flags. The tests exercised recovery from a disconnected request, an HTTP 503, and a truncated HTTP 200 body in succession. They also verified immediate handling of HTTP 401 and propagation of an inner CIW diagnostic. Both Cargo files matched their original SHA-256 digests.

The fresh SMIC55 session `1797129768086905395-288262-0` ran `deepseek-v4.1-flash-1017` with a 60-step limit and 300,000-byte context budget. The run archive is `ic_agent_runs/zyn_miller_selfhealed_r2`, relative to the SMIC55 project. The candidate name requested in the prompt was `miller_ota_2stage_selfhealed_r2`. The turn used the immutable staged baseline and ran without external layout repairs.

The turn stopped at the step limit after 60 model steps and 73 tool calls. The model completed schematic sizing, ran the GNN, and generated placement SKILL. The Bridge exposed the inner error in observation 62 when loading the placement. The compensation capacitor `CC` exceeded the placement envelope with bounds `((15.66 -1.395) (57.36 28.305))`. The candidate cell and layout lookup returned `(nil nil)` in observation 71. The run produced no saved candidate layout, routing, Calibre LVS or xRC results, or post-layout Spectre data. All five post-layout acceptance targets remain unverified, as do the xRC exit codes and extracted Spectre error count.

| Measurement | Extracted target | Staged broken extraction | Last candidate schematic trial |
| --- | ---: | ---: | ---: |
| Gain at 1 Hz (dB) | ≥ 65 | 48.522044 | 72.156215 |
| Unity-gain bandwidth (MHz) | ≥ 20 | 10.266327 | 27.293445 |
| Phase margin (°) | ≥ 50 | 68.474012 | 63.245118 |
| DC output (V) | 0.45–0.75 | 1.086508 | 0.598762 |
| Supply current (µA) | | 158.896259 | 395.731986 |
| Spectre errors | 0 | 0 | 0 |
| Extracted resistors / capacitors | | 5,641 / 1,702 | — |
| Calibre LVS | CORRECT | CORRECT | — |

The electrical results were independently recomputed from ASCII PSF and Spectre logs. The schematic trial is observation 56, which simulated `work/design_v6.scs` and saved its artifacts in `ic_agent_runs/spectre_sim_1797130457095112497_288262_7`. The baseline R/C counts came from its three extracted netlist files. The run archive contains `independent-baseline.json`, `independent-schematic-candidate.json`, and `independent-candidate.jsonl`.

The final health check received RFB banners on `5911–5915`, `5955`, and `5956`. Both HTTP endpoints on `8765` and `6080` returned 200. The `:55` and `:56` Bridges reported `ok=true` on their existing loopback listeners. All 56 manifest entries for the protected files and staged baseline matched, including the inverter's `layout.oa` SHA-256 `387c157882ad852a070b7bd39226253d50897ccd9c5c4057312314e6b118cf9d`. The system-managed workbench remained healthy on its existing binary. Replacing the running workbench requires authorization to restart its system unit, which the `zyn` SSH session lacked. The unattended turn used the rebuilt debug binary.

## Passive footprint estimation

Read-only Bridge session `1797131478780297848-304337-0` measured the original `mom_2t_ckt` at R0, with OA bounds `((12.45 20.0) (52.75 46.9))` µm and dimensions 40.3 × 26.9 µm. For the same nominal `lr=40 µm, nf=135, bm=1, tm=4`, a fresh R0 instance generated in an unsaved scratch view measured 41.7 × 29.7 µm. The R90 instance measured 29.7 × 41.7 µm. This accounts for the failed envelope in r2.

| Finger length (µm) | Fingers | Fresh R0 width (µm) | Fresh R0 height (µm) |
| ---: | ---: | ---: | ---: |
| 10 | 31 | 11.7 | 8.9 |
| 20 | 31 | 21.7 | 8.9 |
| 20 | 61 | 21.7 | 14.9 |
| 40 | 135 | 41.7 | 29.7 |
| 40 | 136 | 41.7 | 29.9 |

The SMIC55 PCell profile estimates R0 width as `lr + 1.70 µm` and height as `(nf − 1) × 0.20 µm + 2.90 µm`. The placer also accepts custom finger pitch and overheads for uncalibrated arrays or uses `w` and `l` for rectangular passives. Explicit width and height act as minimum extents. For the SMIC55 MOM, the simulator alias `lf` maps to OA's `lr`. Generated SKILL centers the actual PCell within the slot and verifies its bounds before saving.

Bridge session `1797131727042348625-308617-0` applied the generated placement in an unsaved scratch view using the rejected r2 placement inputs. The placer reported zero overlaps and 1.502 µm minimum clearance. All nine instances passed their OA envelope checks, and the minimum clearance between the measured instance boxes was 2.932 µm. The MOM's verified bounds were `((16.36 0.005) (58.06 29.705))` µm inside its 41.71 × 29.71 µm slot. The measurement sweep and scratch receipts are archived under `ic_agent_runs/zyn_miller_selfhealed_r3`. As `zyn`, Linux passed all 115 tests under `RUSTFLAGS="-D warnings" cargo test --locked` and rebuilt the locked debug binary. Both Cargo files matched their original SHA-256 digests.

## Unattended r3 turn

Session `1797131730615077325-308946-0` ran one fresh unattended user turn with `deepseek-v4.1-flash-1017`, a 60-step limit, and a 300,000-byte context budget. It used the staged broken extraction and saved `AnalogHarnessOpamp_G1hXDs0F/miller_ota_2stage_selfhealed_r3/layout`. The run ended at the step limit after 60 model steps and 75 tool calls. All candidate edits were made by the turn.

The first r3 placement supplied custom overheads that took precedence over the built-in estimate in the run binary. The Bridge rejected the slot in observation 35. The agent retried with explicit size hints and saved all nine instances in observation 39. Observation 40 measured the freshly placed MOM at 31.7 × 46.7 µm for `lr=30 µm` and `nf=220`. The final code gives the built-in estimate precedence over custom array inputs for this PCell. After the turn, the final build passed all 115 tests with warnings treated as errors. Scratch Bridge session `1797132564352044756-320170-0` used the originally rejected r3 arguments and passed all nine OA envelope checks with zero planned overlaps and 3.002 µm planned clearance. This probe saved no layout.

The full-design routing attempts in observations 57, 60, and 67 each routed eight nets and failed on `ibias`. Observations 74 and 75 generated separate SKILL files for the other eight nets and for `ibias`. The step limit arrived before the turn applied those files or checked their combined geometry. The candidate has saved placement and pin readback. It produced no candidate Calibre LVS report, xRC stage logs, extracted netlist, or post-layout Spectre data.

| Measurement | Post-layout target | Staged broken extraction | r3 schematic trial | r3 extracted |
| --- | ---: | ---: | ---: | --- |
| Gain at 1 Hz (dB) | ≥ 65 | 48.522044 | 70.341350 | Unverified |
| Unity-gain bandwidth (MHz) | ≥ 20 | 10.266327 | 31.191867 | Unverified |
| Phase margin (°) | ≥ 50 | 68.474012 | 56.493851 | Unverified |
| DC output (V) | 0.45–0.75 | 1.086508 | 0.534756 | Unverified |
| Supply current (µA) | | 158.896259 | 276.301462 | Unmeasured |
| Spectre errors | 0 | 0 | 0 | No run |
| Calibre LVS | CORRECT | CORRECT | | No run |
| xRC stage exit codes | 0, 0, 0 | | | No run |

The r3 schematic measurements were independently recomputed from ASCII PSF and the Spectre log for observation 29, under `ic_agent_runs/spectre_sim_1797132039258710586_308946_10`. The ordered trace, independent measurements, Linux build and test logs, scratch receipts, and final service and checksum receipts are archived under `ic_agent_runs/zyn_miller_selfhealed_r3`.

All five team VNC ports and both task displays returned RFB banners. The `:55` workbench and noVNC returned HTTP 200 on ports `8765` and `6080`. The `:55` and `:56` Bridges reported `ok=true` on the same loopback listeners and CIW PIDs. All 56 protected-file and baseline checksums matched, including the inverter's `layout.oa` SHA-256 `387c157882ad852a070b7bd39226253d50897ccd9c5c4057312314e6b118cf9d`. The Cargo manifest and lockfile checksums matched on Linux and macOS.
