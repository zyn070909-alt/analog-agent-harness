# v2 lab verification with the trained three-layer GNN

Run on 2026-12-12 against `3f623abecb99a92dd0de57cec9b6fe70d928fd86` on `RFRL39@10.161.120.118`.

| Check | Observed result |
| --- | --- |
| Deployment | Tracked `src/`, `configs/`, `Cargo.toml`, and `Cargo.lock` matched the source by SHA-256. The sync included the documentation and training fixtures needed by the test suite. |
| Build | Linux `RUSTFLAGS="-D warnings" cargo test --locked` passed 105 tests with 0 failures and 0 compiler warnings. `cargo build --locked --bin ic-agent` rebuilt the debug binary. macOS `cargo check --locked` passed. |
| ZYN on `:55` | Xvnc and the Virtuoso CIW were live. The authenticated Bridge probe returned `bridge.ok=true` for the configured ZYN project, which resolves to `/home/RFRL39/projects/ZYN`. noVNC `127.0.0.1:6080/vnc.html` and the rebuilt web service at `127.0.0.1:8765/` both returned HTTP 200. |
| SMIC55 on `:56` | Xvnc and the Virtuoso CIW were live. The authenticated Bridge probe returned `bridge.ok=true` for `/home/RFRL39/smic55_opamp_test`. The CIW reported that the configured SMIC55 technology library was missing. |
| Spectre optimization | Spectre identified itself as `23.1.0.242.isr1`. The optimizer received the parameterized baseline `w_in=8u, l_in=0.5u, w_load=12u, l_load=0.5u, w_tail=8u` and all five requested constraints. It failed before simulation while resolving the missing `l0055ll_v1p16_spe.lib` include. Convergence metrics and an error count are unavailable. |
| GNN and placement | `gnn_analyze_netlist` reported 3 layers, 6 MOSFETs, 8 nets, and 3 symmetry pairs. `analog_place_layout` emitted SKILL with 0 estimated overlaps and 0 µm symmetry error. Virtuoso executed the emitted script and reported `Cannot open layout master smic55llrf_121825/n12ll`. No layout was saved for `AnalogHarnessOpamp_G1hXDs0F/basic_opamp_v2_autoplace/layout`. |
| Pin extraction, routing, LVS and PEX | Blocked at OA placement. The configured layermap, LVS deck, PEX deck, and xRC directory are also missing. No live LVS comparison or xRC exit code was produced. |

The lab requires the SMIC55 PDK at the root referenced by `cds.lib`, the Spectre testbench, and `ic_agent_pdk.json` under `/home/project/SMIC55LL_1P6M_2TM`.

Evidence on the lab host is under `/home/RFRL39/smic55_opamp_test/live_v2_verify/`. It includes `linux-test.log`, `linux-build.log`, `service-check.txt`, `sniff-final-{55,56}.json`, and the `optimizer.json`, `gnn.json`, `place.json` and `apply-place.json` receipts. Deterministic function requests drove the production dispatcher against the real lab services. The 11 protected OA files sampled before the run matched their recorded SHA-256 checksums afterward.
