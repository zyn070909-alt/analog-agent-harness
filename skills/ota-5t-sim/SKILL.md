---
name: ota-5t-sim
description: Size and verify a five-transistor OTA in Spectre for SMIC110 or SMIC55.
---
# Five-transistor OTA

## Structure
Use matched NMOS M1/M2 with common sources at the M5 NMOS tail drain.
Tie M1 drain to diode-connected PMOS M3 and both mirror gates. M4 and M2
drains form out. Connect M1 gate to inp, M2 to inn, M5 to vb. Tie bulks
to the appropriate rails. Parameterize Wn, Ln, Wp, Lp, Wtail, Ltail and vb.
Share parameters within each matched pair and keep finger counts equal.

## Sizing
For SMIC110 and SMIC55 independently verify device flavor, rated VDD, model
section, minimum length and width grid in the selected PDK. Start with
Ln = Lp = 2 Lmin, Ltail = 3 Lmin where legal. Recalculate widths for each
deck from its operating-point data. At balance ID = Itail/2, so the
strong-inversion estimate ID = μCox(W/L)Vov²/2 gives W = 2ID L/(μCox Vov²).
Use Itail for M5. Verify gm and gds in Spectre. The mirror adds the two
half-circuit currents, giving Gm ≈ gm1, Rout ≈ 1/(gds2+gds4),
A0 ≈ Gm Rout and UGB ≈ Gm/(2πCL) for a dominant output pole.

## Verification
1. Include the approved model section in ota.scs. Set CL, VDD, vb and input
   common mode from the specification. Save DC bias, supply current and device
   operating points. Sweep differential voltage and check saturation and swing
   Vtail + VDSsat2 ≤ Vout ≤ VDD − |VDSsat4|. Report Idd = −I(VDD).
2. Bias at the linear operating point. Apply AC 0.5 V at 0° and 180°.
   Sweep logarithmically through unity. Report DC gain in dB, first downward
   unity crossing and PM = 180° + unwrapped loop phase there for unity feedback.
3. Close unity feedback at inn. Apply small and large steps on inp, run tran,
   measure settling, slew and clipping. Repeat for specified corners and loads.
4. Run run_spectre_sim first. Confirm metric keys and units. Invoke
   delegate_schematic_optimization with netlist_path ota.scs, mode dc_ac_opamp,
   parameters containing name, min, initial, max and unit for each legal size,
   constraints such as {"metric":"ugf_hz","op":">=","target":10000000}
   (illustrative 10 MHz), max_trials 12 and timeout_secs 90. Use the specified
   gain, UGB, PM, swing and Idd limits. Verify unreported metrics separately.
   Re-run the best parameters and report remaining violations and trace_span_id.
