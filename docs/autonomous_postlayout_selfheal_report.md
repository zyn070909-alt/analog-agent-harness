# Autonomous SMIC110 OTA post-layout self-healing

On December 12, 2026, `ic-agent` ran `deepseek-v4.1-flash-1017` on `RFRL39@10.161.120.118`, bound to `/home/project/SMIC110MMRF/ZYN` and Virtuoso `DISPLAY=:55`. Session `1797046289778700088-56631-0` completed **one unattended user turn in 37 model steps and 47 tool calls**. The first routed candidate in that turn passed every extracted target. The agent generated its own route-input transformation using the candidate CDL, transformed OA pin boxes, and GNN output. The successful turn used zero external manual repair scripts.

## Independent measurements

Both circuits use the same six-transistor topology, TT models, 27 °C, 1.2 V supply, 0.65 V input common mode, 30 µA reference, and 1 pF output load. Gain is `20 log10(|Vout / (Vinp − Vinn)|)` at 1 Hz. Unity gain and phase margin were recomputed from the descending 0 dB crossing in the Spectre ASCII AC sweep, with interpolation in log frequency. Vout and Idd came from the ASCII DC operating point.

| Post-layout measurement | Limit | Broken OTA | Self-healed OTA |
| --- | ---: | ---: | ---: |
| Gain at 1 Hz (dB) | ≥ 40 | 37.875314 | **44.566541** |
| Unity-gain bandwidth (MHz) | ≥ 40 | 28.541175 | **51.953678** |
| Phase margin (°) | ≥ 75 | 89.167036 | **82.111210** |
| Vout (V) | 0.50–0.85 | 0.771079 | **0.637056** |
| Idd (µA) | ≤ 120 | 58.255774 | **87.042669** |
| Calibre LVS | CORRECT | CORRECT | **CORRECT** |
| 1P6M xRC resistors / capacitors | | 276 / 412 | **550 / 344** |
| Spectre errors | 0 | 0 | **0** |

Both Spectre runs completed with one SFE-1131 warning for a duplicate `scale` scope option. The candidate LVS report shows 6 matched ports, 8 matched nets, and 6 matched MOSFETs, with zero unmatched objects. The staged Spectre PEX include tree matched the candidate Calibre output line for line apart from rewritten include paths.

## Run evidence

Paths are relative to the lab project root. The baseline OA cell is `ZYN_BRIDGE_DAY1/ota_smic110_broken/layout`. Its CDL, parameterized schematic deck, PEX testbench template, extraction, and Spectre results are under `ic_agent_runs/smic110_selfheal_base`. The baseline stream-out and LVS report are under `ic_agent_runs/calibre_ota_smic110_broken_1797045571771741672_43674_0`.

| Candidate artifact | Path |
| --- | --- |
| OA layout | `ZYN_BRIDGE_DAY1/ota_smic110_selfhealed/layout` |
| Generated CDL | `ic_agent_runs/smic110_selfheal_cand2/ota_smic110_selfhealed.cdl` |
| Three-layer GNN result | `ic_agent_runs/gnn_analyze_netlist_1797046937688289409_56631_194/result.json` |
| Placement SKILL | `ic_agent_runs/analog_place_layout_1797046946668663889_56631_195/layout.il` |
| Extracted OA pins | `ic_agent_runs/virtuoso_extract_pins_1797046979257922132_56631_196/result.json` |
| Route input and generated SKILL | `ic_agent_runs/smic110_selfheal_cand2/route-input.json`, `ic_agent_runs/analog_route_layout_1797047035113633540_56631_197/layout.il` |
| Calibre LVS | `ic_agent_runs/calibre_ota_smic110_selfhealed_1797047076970244408_56631_198/lvs/lvs.report` |
| xRC output | `ic_agent_runs/calibre_ota_smic110_selfhealed_1797047076970244408_56631_198/pex/distributed.dist` and sibling extraction files |
| Post-layout testbench | `ic_agent_runs/smic110_selfheal_cand2/ota_smic110_selfhealed_post.scs` |
| Spectre log and PSF | `ic_agent_runs/spectre_sim_1797047135150006801_56631_199` |

The saved trace records baseline diagnosis at observation 9, four optimizer calls at 16–18 and 21, and the rounded schematic sizing check at 26. The selected W/L in µm was 27/4 for the input pair, 9/1 for the load mirror, 12/0.5 for the tail device, and 6/0.5 for the bias reference. Observations 27–32 cover GNN inference, placement, Bridge application, and OA pin extraction. The agent corrected a route-width validation error at observation 35, routed 8/8 nets at 37, and applied the generated geometry at 39. Observations 40, 44, and 45 record LVS and extraction, the simulation of that exact extraction, and the passing targets.

The full ordered trace with call arguments, `session.json`, per-call observations, and `verified-artifacts.sha256` are under `ic_agent_runs/smic110_selfheal_base/unattended-rerun-state/1797046289778700088-56631-0`. The agent’s final reply is `ic_agent_runs/smic110_selfheal_base/unattended-rerun.final.txt`. The persisted trace gives four optimizer calls, correcting the final reply’s count of three.

## Harness changes and checks

- `diagnose_postlayout` reports DC/AC measurements, requested target shortfalls, and ranked xRC parasitics. `run_spectre_sim` binds an explicit extracted netlist to a testbench marker and stages its include tree.
- Placement and routing persist complete generated SKILL. GNN analysis and OA pin extraction persist complete JSON so the agent can reuse geometry and hints across tool calls.
- The initial session `1797045807603012079-47359-0` reached the 24-step cap after placement. The stale candidate layout was archived and removed before the fresh turn. The successful run set `IC_AGENT_MAX_MODEL_STEPS=48` and `IC_AGENT_CONTEXT_BYTES=270000` to retain the observations needed for the full flow.
- Linux `RUSTFLAGS="-D warnings" cargo test --locked` passed all **110** tests. macOS `RUSTFLAGS="-D warnings" cargo check --locked` passed. The rebuilt web service returned HTTP 200 on port 8765. Before/after SHA-256 manifests matched for all three files in `ZYN_BRIDGE_DAY1/inv_fix_KMHIBp`.
