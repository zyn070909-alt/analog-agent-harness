# Day 2 ablation and figure evidence

The outcome is task completion based on archived tool receipts. The three configurations used different task sets and sample counts. The percentages describe these six recorded attempts and do not estimate comparative reliability.

## Framework ablation

Lab session JSON and numbered observations are under `/home/RFRL39/.local/state/ic-agent/sessions/<ID>/`. Numbered observations are named `observation-NNNNNN.json`. The legacy Python logs are under `/home/project/SMIC110MMRF/ZYN/autonomous_runs/<ID>/` and mirrored in [the repo archive](../experiments/cmos_week1_2026_12_05/results/lab/autonomous_runs/).

| Configuration | Completion | Task and exact session ID | Outcome and evidence |
| --- | ---: | --- | --- |
| Legacy Python + raw SKILL | 0/2 (0%) | SMIC110 inverter, `deepseek_ktumwy70` | Repeated inspection, invalid `dbCopyCellView` arguments and a candidate lock consumed the available context and decision budget. No qualified candidate was observed. See `session_summary.json` and the archived per-step `result_*.json`. |
| Legacy Python + raw SKILL | | SMIC110 inverter, `deepseek_emddr0d_` | Step 13 returned 127 because the host lacked a `python` command. The session stopped at its budget without a qualified candidate. See `result_013.json` and `session_summary.json`. |
| Rust without structured OA primitives | 0/1 (0%) | SMIC110 inverter, `1796778198057946458-452592-0` | Raw SKILL failed on reserved variable `t` (obs. 4), a nil formatting argument (7), a DB object passed to `length` (9), and a library string passed where `dbCreateParamInst` needed a DB object (24). The run reached the 24-model-step cap without completing sizing and simulation. See `session.json` and `/home/RFRL39/ic-agent-audit/target/stage2-1796778196625734459/turn.log`. |
| Full Rust `ic-agent` + structured OA primitives and closed-loop verification | 3/3 (100%) | SMIC110 sizing, `1796779503491547486-464929-0` | OA copy and resize readback (obs. 9, 12), LVS `CORRECT` and 45R/80C PEX (16), and Spectre comparison (19). Calibre also recorded 7 core DRC violations and 45 border findings. Completion here denotes the sizing and measurement objective. |
| Full Rust `ic-agent` | | SMIC55 sizing, `1796963051627380612-710007-0` | `size_opamp` evaluated four Spectre DC/AC trials. Trial 4 met gain, bandwidth, current and output-bias constraints (obs. 6). Lab audit copy is `/home/RFRL39/ic-agent-audit/day1-evidence.Zxe9RmNE/smic55-observation-6.json`. |
| Full Rust `ic-agent` | | OA route writeback, `1796963214623709213-712389-0` | A deterministic tool sequence copied and routed a separate candidate, saved four paths and a via, and independently reopened it with 33 shapes (baseline 29) and one via (baseline zero). Obs. 1–2 prove the write and readback. Display failed at obs. 3 (`hiZoomFit` undefined), and the session ended with model error. Follow-up `1796963247524954968-712882-0` opened the candidate read-only. See `/home/RFRL39/ic-agent-audit/day1-evidence.Zxe9RmNE/oa-write-observation-{1,2,3}.json`. |

The writeback preparation sessions were `1796963086538328300-710421-0` (baseline geometry), `1796963114071789563-710776-0` (via definition), `1796963177779424949-711490-0` (candidate copy) and `1796963195481010416-712072-0` (route generation). See [Day 1 evidence](day1_sprint_evidence.md) for the OA baseline checksums and the Linux run with 55 passing Rust tests.

## Figure index

| Figure | Content | Source and interpretation |
| --- | --- | --- |
| [1. Virtuoso routed layout](figures/fig1_virtuoso_routed_layout.png) | Live 1920 × 1200 capture from Xvnc `:55`, showing `ZYN_BRIDGE_DAY1/inv_cand_routed_day1/layout`. | Target X11 window verified in read mode. The screenshot shows the OA writeback candidate. |
| [2. SMIC110 inverter](figures/fig2_smic110_inverter_comparison.png) | Transient overlay and timing bars. Baseline → optimized, in ns: tpLH 10.987 → 5.636, rise 23.890 → 12.306, tpHL 4.713 → 4.753, fall 9.026 → 9.028. | Under `/home/project/SMIC110MMRF/ZYN/`, baseline `finish_mpmmmlfy/post/waves.csv` and `post/metrics.json`, optimized `ic_agent_runs/spectre_1796904658842027431_616428_0/post/waves.csv`. Optimized metrics are in session `1796904655139390187-616428-0`, obs. 1. |
| [3. SMIC55 op amp](figures/fig3_smic55_opamp_optimization.png) | Trial 1 → trial 4: 35.93 → 39.17 dB, 47.68 → 50.37 MHz, 87.63° → 80.63°, 77.09 → 77.67 µA, 0.687 → 0.700 V. | `1796963051627380612-710007-0`, obs. 6. Trial 4 passed gain ≥38 dB, UGB ≥50 MHz, current ≤120 µA and output bias 0.50–0.85 V. |
| [4. Ablation and routing](figures/fig4_ablation_and_gnn_routing.png) | Left, archived task outcomes. Right, inverter symmetry error 3.8 → 0.2 µm (−94.7%), six-transistor OTA vias 6 → 2 (−66.7%) and parasitic cost 131.29 → 97.71 (−25.6%). | Inverter `1796890385178665674-610890-0`, obs. 2–3, used OA pin geometry. OTA `1796891049368537122-616428-0`, obs. 7–8, used the same GNN hints and pin grid in both modes with mode-default via cost. At equal via cost (obs. 10–11), both modes used two vias and parasitic cost went from 110.35 to 97.71. Cost is a routing-model score. See [Stage 3 evidence](stage3_gnn_router_and_opensource_digest.md). |
