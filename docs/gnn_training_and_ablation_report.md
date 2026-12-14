# Multi-topology GNN training and held-out ablation

The three-layer GNN reached **0.982124079916** symmetry-pair micro-F1 and **0.898670044332** sensitive-net micro-F1 across 290 held-out examples. Both learned models recovered more annotated pairs than the fixed baseline. The three-layer model improved sensitive-net precision and missed 64 positive net instances. All three methods got every pair and net label correct on the two original-name SMIC55 circuits.

![Training and validation loss and held-out F1](figures/fig10_gnn_training_and_ablation.png)

## Dataset

| Split | Schematics | Randomized per schematic | Original-name SMIC55 | Examples |
|---|---:|---:|---:|---:|
| Train | 16 | 64 | 0 | 1,024 |
| Validation | 5 | 32 | 0 | 160 |
| Test | 9 | 32 | 2 | 290 |
| Total | 30 | | 2 | 1,474 |

- **Train** includes the inverter, diode-connected MOS, resistive and active-load common-source stages, common-gate stage, resistive and complementary source followers, simple/cascode/Wilson/wide-swing mirrors, resistively loaded and source-degenerated differential pairs, transmission gate, cross-coupled latch, and Schmitt trigger.
- **Validation** includes the cascode common-source stage, current-starved inverter, Gilbert mixer, telescopic cascode OTA, and symmetrical OTA.
- **Test** includes the SMIC55 6T `basic_opamp`, SMIC55 8T `miller_ota_2stage`, 5T OTA, PMOS-input OTA, folded-cascode OTA, two-stage comparator, StrongARM comparator, rail-to-rail input stage, and bandgap PTAT core.

The two archived circuits retain their MOS models, W/L, and connectivity from the [6T source CDL](evidence/smic55_opamp_pex/source.cdl) and [Miller source CDL](evidence/smic55_miller_ota/source.cdl). The other 28 are hand-authored schematics of standard circuit building blocks. Topologies were allocated before augmentation. A canonical graph check found 28 distinct D/G/S/B incidence graphs after suppressing polarity, geometry, names, and passives. The common-gate and resistive source-follower schematics share a train graph under this check. The NMOS and PMOS 5T OTA variants share a held-out graph. Every incidence graph belongs to exactly one split.

The generator randomizes instance names, net names, and device row order. W and L receive graph-wide log-uniform factors of ±0.20 and ±0.11, correlated nominal-geometry factors of ±0.14 and ±0.09, and independent log-scale mismatch of ±0.009. Annotations mark differential, mirror, and other intentional matched pairs. Sensitive nets are annotated by schematic role, including high-impedance gain nodes, mirror references, differential inputs, and compensation terminals. Rails and low-impedance or noncritical connections are negative. Each MOS-visible net has a binary label.

## Architecture and evaluation

The graph has separate MOS-device and net nodes with eight features each. The device features encode node type, MOS polarity, scaled log W/L, diode connection, and structural source rail. Net features encode node type, log pin counts by D/G/S/B, and a structural rail flag. The learned path determines polarity from the model and rail status from terminal incidence.

Each layer updates both node types synchronously. For target type **t**, node **i**, and terminal type **r**, the update is

```math
h_i^{(l+1)} = \operatorname{normalize}\!\left[\tanh\!\left(
b_t^{(l)} + h_i^{(l)} W_{t,0}^{(l)} +
\sum_{r\in\{D,G,S,B\}} \operatorname{mean}_{j\in N_r(i)} h_j^{(l)} W_{t,r}^{(l)}
\right)\right].
```

A missing port neighborhood contributes zero. A symmetric pair head uses the mean, absolute difference, and elementwise product of device embeddings, plus ten terminal-incidence features. The net head uses the final net embedding and its original features. Both heads use 16 tanh units and one sigmoid output. The pair decoder filters for comparable models and dimensions, then greedily picks disjoint pairs above its threshold. The net decoder gives structural body-reference rails zero risk and classifies remaining nets at its threshold.

NumPy float64 training used seed 551203, Adam at 0.008, mini-batches of 32 graphs, and 100 epochs. A central finite-difference check verified the analytic gradients. Each model selected its minimum joint validation binary cross-entropy checkpoint, then selected pair and net thresholds independently by validation micro-F1 on a 0.05 grid. Both checkpoints were at epoch 1. The one-layer thresholds were 0.50 and 0.50, and the three-layer thresholds were 0.50 and 0.55. The fixed baseline replays the three fixed Rust projections, legacy rail logic, 0.80 cosine threshold, role-prioritized disjoint matching, risk formula, and 0.60 risk threshold from commit `63b27b3`.

All methods scored the same test set, including the two nominal original-name records. Pair evaluation treats each unordered pair as a binary detection and pools all annotated roles. Net sensitivity is also binary. Precision is TP/(TP+FP), recall is TP/(TP+FN), and F1 is 2TP/(2TP+FP+FN). Micro-averages pool TP, FP, and FN across examples. The tables display rounded values and include counts for reconstructing exact metrics.

## Held-out results

| Method | Task | TP | FP | FN | Precision | Recall | F1 |
|---|---|---:|---:|---:|---:|---:|---:|
| Fixed heuristic | Symmetry pairs | 806 | 2 | 160 | 0.997524752475 | 0.834368530021 | 0.908680947012 |
| Fixed heuristic | Sensitive nets | 1483 | 448 | 0 | 0.767995857069 | 1.000000000000 | 0.868775629760 |
| 1-layer GNN | Symmetry pairs | 932 | 4 | 34 | 0.995726495726 | 0.964803312629 | 0.980021030494 |
| 1-layer GNN | Sensitive nets | 1419 | 384 | 64 | 0.787021630616 | 0.956844234659 | 0.863664029215 |
| 3-layer GNN | Symmetry pairs | 934 | 2 | 32 | 0.997863247863 | 0.966873706004 | 0.982124079916 |
| 3-layer GNN | Sensitive nets | 1419 | 256 | 64 | 0.847164179104 | 0.956844234659 | 0.898670044332 |

### Naming breakdown

| Method | Names | Task | TP | FP | FN | Precision | Recall | F1 |
|---|---|---|---:|---:|---:|---:|---:|---:|
| Fixed heuristic | Randomized (288) | Symmetry pairs | 800 | 2 | 160 | 0.997506 | 0.833333 | 0.908059 |
| Fixed heuristic | Randomized (288) | Sensitive nets | 1472 | 448 | 0 | 0.766667 | 1.000000 | 0.867925 |
| Fixed heuristic | Original SMIC55 (2) | Symmetry pairs | 6 | 0 | 0 | 1.000000 | 1.000000 | 1.000000 |
| Fixed heuristic | Original SMIC55 (2) | Sensitive nets | 11 | 0 | 0 | 1.000000 | 1.000000 | 1.000000 |
| 1-layer GNN | Randomized (288) | Symmetry pairs | 926 | 4 | 34 | 0.995699 | 0.964583 | 0.979894 |
| 1-layer GNN | Randomized (288) | Sensitive nets | 1408 | 384 | 64 | 0.785714 | 0.956522 | 0.862745 |
| 1-layer GNN | Original SMIC55 (2) | Symmetry pairs | 6 | 0 | 0 | 1.000000 | 1.000000 | 1.000000 |
| 1-layer GNN | Original SMIC55 (2) | Sensitive nets | 11 | 0 | 0 | 1.000000 | 1.000000 | 1.000000 |
| 3-layer GNN | Randomized (288) | Symmetry pairs | 928 | 2 | 32 | 0.997849 | 0.966667 | 0.982011 |
| 3-layer GNN | Randomized (288) | Sensitive nets | 1408 | 256 | 64 | 0.846154 | 0.956522 | 0.897959 |
| 3-layer GNN | Original SMIC55 (2) | Symmetry pairs | 6 | 0 | 0 | 1.000000 | 1.000000 | 1.000000 |
| 3-layer GNN | Original SMIC55 (2) | Sensitive nets | 11 | 0 | 0 | 1.000000 | 1.000000 | 1.000000 |

### Per-topology breakdown

Each of the archived SMIC55 rows has 33 examples. Each other row has 32. Entries show precision, recall, and F1. Exact counts for all rows are in the [machine-readable results](../gnn_training/results.json).

#### Symmetry pairs

| Topology | Fixed P / R / F1 | 1-layer P / R / F1 | 3-layer P / R / F1 |
|---|---:|---:|---:|
| `basic_opamp` | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 |
| `miller_ota_2stage` | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 |
| `five_transistor_ota` | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 |
| `pmos_input_ota` | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 |
| `folded_cascode_ota` | 1.000000 / 0.600000 / 0.750000 | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 |
| `two_stage_comparator` | 0.979592 / 0.750000 / 0.849558 | 0.984615 / 1.000000 / 0.992248 | 0.984615 / 1.000000 / 0.992248 |
| `strongarm_comparator` | 1.000000 / 0.800000 / 0.888889 | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 |
| `rail_to_rail_input_stage` | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 |
| `bandgap_ptat_core` | 1.000000 / 0.750000 / 0.857143 | 0.979167 / 0.734375 / 0.839286 | 1.000000 / 0.750000 / 0.857143 |

#### Sensitive nets

| Topology | Fixed P / R / F1 | 1-layer P / R / F1 | 3-layer P / R / F1 |
|---|---:|---:|---:|
| `basic_opamp` | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 |
| `miller_ota_2stage` | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 | 1.000000 / 1.000000 / 1.000000 |
| `five_transistor_ota` | 0.800000 / 1.000000 / 0.888889 | 0.800000 / 1.000000 / 0.888889 | 1.000000 / 1.000000 / 1.000000 |
| `pmos_input_ota` | 0.800000 / 1.000000 / 0.888889 | 0.800000 / 1.000000 / 0.888889 | 0.800000 / 1.000000 / 0.888889 |
| `folded_cascode_ota` | 0.363636 / 1.000000 / 0.533333 | 0.444444 / 1.000000 / 0.615385 | 0.500000 / 1.000000 / 0.666667 |
| `two_stage_comparator` | 0.857143 / 1.000000 / 0.923077 | 0.857143 / 1.000000 / 0.923077 | 0.857143 / 1.000000 / 0.923077 |
| `strongarm_comparator` | 0.857143 / 1.000000 / 0.923077 | 0.800000 / 0.666667 / 0.727273 | 0.800000 / 0.666667 / 0.727273 |
| `rail_to_rail_input_stage` | 0.750000 / 1.000000 / 0.857143 | 0.750000 / 1.000000 / 0.857143 | 0.857143 / 1.000000 / 0.923077 |
| `bandgap_ptat_core` | 0.833333 / 1.000000 / 0.909091 | 0.833333 / 1.000000 / 0.909091 | 1.000000 / 1.000000 / 1.000000 |

## Reproduction and verification

Run from the repository root with NumPy. Matplotlib is required for the plot.

```sh
python3 gnn_training/dataset.py /tmp/analog-gnn-dataset.jsonl
OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1 python3 gnn_training/train_gnn.py
python3 gnn_training/plot_results.py
RUSTFLAGS="-D warnings" cargo check --locked
RUSTFLAGS="-D warnings" cargo test --locked gnn_constraints -- --nocapture
```

The trainer exports [weights](../configs/gnn_weights.json), [reference outputs](../gnn_training/parity_reference.json), and all 100 train/validation loss values and test counts in [results.json](../gnn_training/results.json). An integer-serialization error interrupted the initial parity export after the metrics had been saved. The reference was regenerated from the same frozen weights without rescoring the ablation. The Rust parity test parses both archived CDL files and checks embeddings, all eligible pair probabilities, all net scores, and the selected labels against Python. Fully renamed copies of both circuits produced the same outputs within the test tolerance of 1e-10. The largest observed absolute difference was 4.441e-16.

On arm64 macOS, the strict warning check passed with the original Cargo manifest and lockfile. The requested suites recorded 5/5 GNN, 6/6 placer, 5/5 paper-spec, and 21/25 runtime passes. The full suite recorded 93 passes and 12 failures with `TMPDIR=/private/tmp`. An archived checkout of `63b27b3` had the identical 12 failing tests in the same environment, with 92 passes. The four runtime failures involve local discovery, workspace shell invocation, or Virtuoso bridge probing on macOS.

## Limitations

- There are two archived PDK designs. The remaining circuits represent hand-authored schematics and lack simulator or extracted-layout qualification. Augmentations within a topology are correlated. The figure uses one seed and shows point estimates.
- Net labels capture schematic intent. Parasitic sensitivity can vary with bias, frequency, loading, and layout. The MOS graph omits passives and BJTs even when the input netlist includes them. The graph cannot directly observe the Miller capacitor or the PNP devices in the bandgap core.
- Validation loss worsened after epoch 1 for both depths, indicating poor transfer as training continued. The three-layer F1 gain over one layer was 0.002103 for pairs and 0.035006 for nets on this split. The results provide no uncertainty estimate across seeds or topology splits.
- The one-partner decoder cannot emit both annotated partners of a shared PTAT current-source branch. Pair metrics pool roles and do not evaluate the accuracy of the role strings assigned to selected pairs. StrongARM sensitivity recall was 0.666667 for both learned models. Folded-cascode sensitive-net precision was 0.500000 for the three-layer model.
- Name invariance covers instance and net renaming at fixed connectivity, models, and ordering. The reference suite does not assert invariance to device row reordering in score ties or validate PDK-specific routing and electrical outcomes.
