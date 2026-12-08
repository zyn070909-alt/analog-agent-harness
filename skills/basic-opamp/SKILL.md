---
name: basic-opamp
description: Design, simulate and size a basic single-stage CMOS op amp in Spectre, with optional native Virtuoso OA and native-netlist verification.
---

Call `design_opamp` with `{}` for design and simulation. When the user requests a native Virtuoso schematic, call it once with `{"native_oa": true}`. Both modes use the session's bound host and project. The project's `cds.lib` must bind `smic55llrf_121825` through literal library table entries, and its Spectre TT model must be readable. Native OA requires a running Harness-owned CIW explicitly bound to that project's library table.

The circuit uses an NMOS differential pair, PMOS current mirror load and NMOS tail-current mirror. Report the conditions, DC bias, supply current, low-frequency differential gain, measured −3 dB bandwidth and unity-gain frequency, and run evidence paths. If a crossing is absent, report the inspected frequency range.

For native OA, report the library, cell/view, saved path and verification from the same tool receipt. The tool checks and saves a new run-specific library and compares its read-only OA readback against that run's saved design and Spectre netlist. If OA fails, report the failed stage and preserve the Spectre run and measurements in the answer. Use the recorded observation for fields omitted from a truncated tool preview.

## Sizing against specifications

For a request to iterate transistor dimensions against specifications, call `size_opamp` once with the user's five limits. For a request that also asks to save OA, regenerate the Spectre netlist from OA and simulate it, set `native_oa: true` in the same call. The tool runs the candidate loop and begins OA only after a candidate meets all direct Spectre constraints. The budget includes the baseline and defaults to 12 trials, with a range of 1–32.

Sizing uses SMIC55LLRF at TT, 27 °C, 1.2 V and 1 pF, with 0.7 V input common mode and 40 µA reference current. If the user requests different test conditions, explain the supported conditions before running. Use the user's thresholds, including later corrections, and ask for any missing limit needed to define acceptance. For example, the request “增益 ≥38 dB、UGF ≥45 MHz、VDD 电流 ≤85 µA、输出静态电压 0.5–0.8 V，迭代 sizing 后用 OA 重新网表化并复验” maps to:

```json
{
  "constraints": {
    "min_gain_db": 38,
    "min_ugf_hz": 45000000,
    "max_idd_a": 0.000085,
    "min_vout_v": 0.5,
    "max_vout_v": 0.8
  },
  "native_oa": true
}
```

Use the receipt to report the requested constraints, number and outcome of trials, selected candidate, and evidence sequence. For the complete flow, require overall `ok: true` and `native_oa.criteria_met: true` before reporting acceptance. Give the native-netlist measurements for gain, unity-gain frequency, supply current and DC output, the OA cellview and the netlist and simulation evidence paths. If a step fails or the budget runs out, state the recorded termination and any measured shortfalls. The full observation preserves candidate dimensions, measurements, failures and evidence. Use `read_observation` with its sequence to look up details from a truncated preview.
