# SMIC Spectre benchmark — 3/4 passed

TT, 27 °C, 1.2 V, 1 pF. Margins relative to each nonzero limit.

| task | status | worst_margin | trials | seconds | spectre_errors |
| --- | --- | --- | --- | --- | --- |
| miller2.smic110.v1 | spec | idd_ua max -113.62% | 1 | 0.411 | 0 |
| miller2.smic55.v1 | pass | vout_v max +12.52% | 1 | 0.944 | 0 |
| ota5.smic110.v1 | pass | vout_v max +12.65% | 1 | 0.772 | 0 |
| ota5.smic55.v1 | pass | vout_v max +12.52% | 1 | 5.685 | 0 |

| Task | Gain (dB) | UGB (MHz) | PM (°) | Output (V) | Supply (µA) | Transient p-p (µV) |
|---|---:|---:|---:|---:|---:|---:|
| miller2.smic110.v1 | 70.04 | 74.78 | 50.92 | 0.69989 | 534.05 | 43.64 |
| miller2.smic55.v1 | 72.27 | 20.42 | 66.57 | 0.69987 | 108.07 | 12.08 |
| ota5.smic110.v1 | 38.20 | 144.75 | 85.09 | 0.69881 | 127.20 | 54.60 |
| ota5.smic55.v1 | 37.36 | 40.60 | 87.71 | 0.69984 | 25.25 | 21.25 |

Gain ≥ 25 dB (OTA5) or 40 dB (Miller2), UGB ≥ 5 MHz, PM ≥ 50°, output 0.4–0.8 V, supply current 0–250 µA, zero Spectre errors. Transient swing is diagnostic only.
