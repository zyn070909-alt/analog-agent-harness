# Stage 3 GNN routing and open-source integration

## Architecture

| Stage | Components | Responsibilities |
| --- | --- | --- |
| 1 | `workspace_tools`, `virtuoso_eval_skill`, `virtuoso_copy_cellview`, `virtuoso_set_instance_params` | Bound workspace operations and CIW execution. Dedicated OA primitives create an independent candidate and verify saved cellview or PCell state. |
| 2 | `run_calibre_flow`, `run_spectre_compare` | Stage stream-out, DRC, LVS and PEX evidence in run directories. Compare pre-layout and extracted simulations. The Calibre receipt exposes PEX output even when core DRC violations prevent overall success. |
| 3A | `analog_route_layout` | Route supplied pins and obstacles on a multilayer Manhattan grid. Report wire length, vias, sensitive-net adjacency, reflected-route mismatch and a parasitic cost score. The optional SKILL preview emits metal paths and lists via coordinates. |
| 3B | `gnn_analyze_netlist` | Read four-terminal MOS connectivity from CDL, SPICE or Spectre. Return device matches, net risk estimates and three fields that merge directly into the routing arguments. |

Stage 3B builds separate MOSFET and net node sets with typed drain, gate, source and bulk edges. For each of three synchronous layers it averages neighbors by terminal type and applies fixed relation-specific projections plus a residual. With `h` the prior node vector and `m_r` the mean across terminal type `r`, the update is `h' = L2Normalize(tanh(W_res h + Σ_r W_r m_r))`. Device pairing combines cosine similarity with connectivity, model and size checks. Routing symmetry uses disjoint net pairs with matching terminal incidence. Risk combines terminal incidence with neighborhood embedding similarity, and the router weight is `1 + 4 × risk`.

## External projects and integration boundaries

| Project | Scope and boundary | Upstream |
| --- | --- | --- |
| Virtuoso Bridge | Agent-to-Virtuoso transport and CIW execution. Harness OA operations use this integration and record readback. | [Virtuoso Bridge](https://github.com/essiloan/EDA-bridge) |
| oa-git | Git-oriented version control for OA schematics, symbols and layouts through SKILL. Version control of OA cellviews is an external workflow. | [oa-git](https://github.com/wsunskyr/oa-git) |
| VCO Design Studio | A shared electrical graph drives LC VCO netlists, native schematic generation, UI and CLI. It is a reference for circuit authoring and export. | [VCO Design Studio](https://github.com/chloeyntu-byte/vco-design-studio) |
| ALIGN | SPICE-to-GDSII layout flow with circuit annotation and PDK rule abstraction. Constraint mapping and comparative benchmarking are future work. | [ALIGN](https://github.com/ALIGN-analoglayout/ALIGN-public) |
| MAGICAL | Analog layout generation with constraint, placement and routing components. Device and net symmetry formats are references for future interchange. | [MAGICAL](https://github.com/magical-eda/MAGICAL) |
| SymDetect | GraphSAGE device-symmetry research implementation with experiments on ALIGN and MAGICAL leaf-level circuits. The harness uses its own fixed-weight Rust forward pass. | [SymDetect](https://github.com/PKU-IDEA/SymDetect) |

## Verified evidence

- **Stage 1.** Live session `1796779503491547486-464929-0` recorded successful workspace calls at observations 2, 5, 6 and 15, OA copy at 9, CIW evaluation at 11 and 13, and PCell resize at 12. The copy receipt showed two devices and four ports. The resize receipt read back `PM0` with `w = 560 nm` and `l = 130 nm`.
- **Stage 2.** Observation 16 in the same session recorded 7 core DRC violations and 45 border findings. LVS reported `CORRECT` and PEX produced 45 resistors and 80 capacitors. The overall Calibre receipt reported an error. Observation 19 recorded a successful Spectre comparison with `Δtphl = +0.314 ns` and `Δtplh = −0.612 ns` for post-layout minus pre-layout.
- **Stage 3A.** Live session `1796890385178665674-610890-0`, observations 2–3, routed four nets in both modes. Reflected-route mismatch went from 3.8 to 0.2 µm and wire length went from 6.0 to 6.4 µm.
- **Stage 3B.** Live Web session `1796891049368537122-616428-0` analyzed `basic-opamp.g13c8nt4/input.scs` at observation 6. The requested `basic_opamp` matched the ADE run directory. The source has top-level MOS instances, and the receipt reports `scope = top_level`. It found six devices and eight nets. Both routing modes completed on the same eight-net pin grid with the same GNN hint fields. The model reached its step limit before producing a final response. The table below comes from the structured CLI observations.

| Detected role | Devices | Cosine similarity |
| --- | --- | ---: |
| Differential pair | `MN1` / `MN2` | 0.999319 |
| Active-load mirror | `MP1` / `MP2` | 0.999680 |
| Bias mirror | `MNTAIL` / `MNREF` | 0.999406 |

The routing symmetry pair was `vinp` / `vinn`. Sensitive net weights were `mirror` 4.695, `ibias` 4.695, `vinp` 4.255, `vinn` 4.256 and `vout` 4.051. The supply rails each received 1.0.

| Live route | Wire length (µm) | Vias | Crosstalk adjacencies | Symmetry error (µm) | Parasitic cost score |
| --- | ---: | ---: | ---: | ---: | ---: |
| Standard A*, default via cost (observation 7) | 27.7 | 6 | 0 | 0.0 | 131.291 |
| GNN + analog-aware, default via cost (observation 8) | 32.1 | 2 | 0 | 0.0 | 97.706 |
| Standard A*, shared via cost of 4 (observation 10) | 29.0 | 2 | 1 | 0.0 | 110.350 |
| GNN + analog-aware, shared via cost of 4 (observation 11) | 32.1 | 2 | 0 | 0.0 | 97.706 |

Linux passed 54 tests with warnings treated as errors. The macOS locked build check passed under the same warning setting. The Web process restarted with its environment preserved and returned HTTP 200 on `127.0.0.1:8765`.

## Future verification

Stage 3 used a synthetic pin grid. PDK-aware via generation, OA route placement, and DRC/LVS/PEX and Spectre verification of the routed OTA remain future work. The parasitic score comes from the grid cost model. Benchmarking against extracted RC and across more topologies remains open.
