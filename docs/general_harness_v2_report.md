# General Analog IC Harness v2

## Paper to placement

`parse_paper_spec` accepts inline text or a bound local `.txt`, `.md` or searchable `.pdf`. PDF input uses `pdftotext -layout`. The parser converts explicit quantities to the tool's units, selects an identified “This work” column in comparison tables, and surfaces missing or conflicting values for confirmation.

The tool drafts parameterized CDL for two-stage Miller, single-stage and folded-cascode OTAs and CMOS inverters. It uses `n12ll/p12ll` for SMIC55 LLRF and `n12/p12` for SMIC110 MMRF. The sizing seeds, bias, compensation and model choices require human review. An unclassified topology leaves the starter CDL unset.

`gnn_analyze_netlist` and `analog_place_layout` resolve numeric CDL parameter defaults. The in-process Miller test passes the starter CDL through both tools and produces an eight-MOSFET placement with zero overlaps, zero symmetry error and SKILL for a new candidate cell. Before calling `optimize_circuit_params`, build a Spectre `.scs` testbench with the reviewed bias, load and model setup. Expose the returned optimizer parameter names as global testbench parameters referenced by the candidate devices, then pass the returned parameter and constraint arrays as `parameters` and `constraints`.

## Router guardrails

`analog_route_layout` accepts optional minimum metal width, power rail width and minimum spacing in micrometers. Width floors apply to routed segments and SMIC55 access metal, with the rail floor applied to recognized supply and ground names. The post-route check measures Euclidean edge clearance between different nets' wire rectangles on the same layer, including segment end caps. It reports the two nets, layer, segment indices and measured clearance for each violation. A violation sets `ok` to false and suppresses route SKILL. Foundry DRC remains the signoff step for the complete layout, including vias, pins and PCells.

## Verification

- macOS warnings-as-errors `cargo check --locked` passed. All 11 new tests passed, including searchable PDF extraction, the paper-to-placement pipeline, and abstract and SMIC55 router spacing and width fixtures.
- The macOS full suite returned 90 passed and 14 failed. An isolated run of base commit `3fc55fa` returned 79 passed and the same 14 failures in bridge, discovery, EDA, runtime and workspace tests.
- `lab_ssh_unreachable`. The single BatchMode SSH probe timed out after five seconds. Linux tests, lab file sync, the port 8765 service restart and live SMIC55 verification remain pending lab access.
