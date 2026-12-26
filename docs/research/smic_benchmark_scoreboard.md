# SMIC Spectre benchmark — 6/7 passed

TT, 27 °C, 1.2 V. Margins relative to each nonzero limit.

| task | status | worst_margin | trials | seconds | spectre_errors |
| --- | --- | --- | --- | --- | --- |
| cascode_mirror.smic110.v1 | pass | compliance_v max +83.33% | 1 | 0.461 | 0 |
| folded_cascode.smic110.v1 | pass | vout_v max +12.62% | 1 | 0.7 | 0 |
| ldo_basic.smic110.v1 | pass | vout_v max +1.68% | 1 | 5.538 | 0 |
| miller2.smic110.v1 | spec | idd_ua max -113.62% | 1 | 0.457 | 0 |
| miller2.smic55.v1 | pass | vout_v max +12.52% | 1 | 5.791 | 0 |
| ota5.smic110.v1 | pass | vout_v max +12.65% | 1 | 0.492 | 0 |
| ota5.smic55.v1 | pass | vout_v max +12.52% | 1 | 0.895 | 0 |

| Task | Metric | Value | Limits |
|---|---|---:|---|
| cascode_mirror.smic110.v1 | error_pct | 0.0013906380117334471 | max 5 |
| cascode_mirror.smic110.v1 | rout_Mohm | 413.11856530288634 | min 1 |
| cascode_mirror.smic110.v1 | compliance_v | 0.09999999999999999 | max 0.6 |
| cascode_mirror.smic110.v1 | spectre_errors | 0 | eq 0 |
| folded_cascode.smic110.v1 | dc_gain_db | 46.78330311165694 | min 40 |
| folded_cascode.smic110.v1 | ugb_mhz | 138.95770044075485 | min 5 |
| folded_cascode.smic110.v1 | pm_deg | 75.07024467929847 | min 50 |
| folded_cascode.smic110.v1 | vout_v | 0.6990597641225537 | min 0.4, max 0.8 |
| folded_cascode.smic110.v1 | idd_ua | 180.9331873156284 | min 0, max 250 |
| folded_cascode.smic110.v1 | tran_pp_v | 7.23320134133898e-05 | diagnostic |
| folded_cascode.smic110.v1 | spectre_errors | 0 | eq 0 |
| ldo_basic.smic110.v1 | vout_v | 0.8022626639609013 | min 0.784, max 0.816 |
| ldo_basic.smic110.v1 | iq_ua | 44.039796051827935 | min 0, max 100 |
| ldo_basic.smic110.v1 | ripple_mv | 10.890500050163233 | max 80 |
| ldo_basic.smic110.v1 | settling_ns | 0 | max 1000 |
| ldo_basic.smic110.v1 | spectre_errors | 0 | eq 0 |
| miller2.smic110.v1 | dc_gain_db | 70.0365340110557 | min 40 |
| miller2.smic110.v1 | ugb_mhz | 74.78188834779897 | min 5 |
| miller2.smic110.v1 | pm_deg | 50.92158085497406 | min 50 |
| miller2.smic110.v1 | vout_v | 0.6998890194053422 | min 0.4, max 0.8 |
| miller2.smic110.v1 | idd_ua | 534.0525674951913 | min 0, max 250 |
| miller2.smic110.v1 | tran_pp_v | 4.364274043111571e-05 | diagnostic |
| miller2.smic110.v1 | spectre_errors | 0 | eq 0 |
| miller2.smic55.v1 | dc_gain_db | 72.26800278604907 | min 40 |
| miller2.smic55.v1 | ugb_mhz | 20.424391785139594 | min 5 |
| miller2.smic55.v1 | pm_deg | 66.57125859078802 | min 50 |
| miller2.smic55.v1 | vout_v | 0.6998748461447643 | min 0.4, max 0.8 |
| miller2.smic55.v1 | idd_ua | 108.0670440573763 | min 0, max 250 |
| miller2.smic55.v1 | tran_pp_v | 1.2082552971137694e-05 | diagnostic |
| miller2.smic55.v1 | spectre_errors | 0 | eq 0 |
| ota5.smic110.v1 | dc_gain_db | 38.1960776925854 | min 25 |
| ota5.smic110.v1 | ugb_mhz | 144.7540882172464 | min 5 |
| ota5.smic110.v1 | pm_deg | 85.09058146294518 | min 50 |
| ota5.smic110.v1 | vout_v | 0.6988123185216828 | min 0.4, max 0.8 |
| ota5.smic110.v1 | idd_ua | 127.1965945721175 | min 0, max 250 |
| ota5.smic110.v1 | tran_pp_v | 5.459784344774565e-05 | diagnostic |
| ota5.smic110.v1 | spectre_errors | 0 | eq 0 |
| ota5.smic55.v1 | dc_gain_db | 37.36372112819173 | min 25 |
| ota5.smic55.v1 | ugb_mhz | 40.600442138678936 | min 5 |
| ota5.smic55.v1 | pm_deg | 87.70775227265564 | min 50 |
| ota5.smic55.v1 | vout_v | 0.699839431213546 | min 0.4, max 0.8 |
| ota5.smic55.v1 | idd_ua | 25.250267281135702 | min 0, max 250 |
| ota5.smic55.v1 | tran_pp_v | 2.1254603583487075e-05 | diagnostic |
| ota5.smic55.v1 | spectre_errors | 0 | eq 0 |

The 2026-12-26 Spectre run used one fixed design per task. All seven simulations
finished with zero errors. Only Miller2 on SMIC 110 nm failed, drawing
534.0525674951913 µA against the 250 µA limit. The LDO stayed within ±8 mV
throughout the sampled load step, so its measured settling time is zero.
See the [fixture definitions](../../benchmarks/smic_bench/README.md) for the
measurement windows and loads.
