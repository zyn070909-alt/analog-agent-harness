# Generic Spectre verification

Run from the repository root on a Linux host with Cadence Spectre, a license and the SMIC110 model paths configured in `configs/pdk_smic110.json`.

```sh
for fixture in cs ring; do
    P0_VERIFICATION_JSON="tests/spectre/$fixture.json" RUSTFLAGS="-D warnings" \
        cargo test --locked live_generic_deck -- --ignored --nocapture || exit 1
done
```

The JSON supplies the runner arguments and metric requests. The test passes the returned project-relative PSF directory to the operating-point reader when requested and to the metric evaluator. Inspect the printed run directory for logs and the staged deck. Only run trusted decks and model configurations. File staging confines project inputs but does not sandbox the Spectre process.

- The common-source input has unit AC magnitude. Gain is measured at the first frequency. Bandwidth uses the first descending crossing 3 dB below that gain.
- The ring starts with an initial condition and skips the transient DC solve. Frequency and swing use samples from 3 ns onward. The separate bias analysis supplies the magnitude of the DC source current in amperes, which differs from time-averaged switching current.
- AC interpolation uses log frequency and dB. Phase margin uses 180 degrees plus unwrapped phase at the first downward unity crossing. Supply the loop response with the appropriate sign convention.
- Transient thresholds default to the midpoint of each signal's observed range. Delay pairs the first reference transition with the next output transition of either polarity. Slew is the largest absolute sample slope. Settling uses the last sample as the final value and a default 1% band.
- Limits use signed distance to the nearest applicable boundary in the reported unit. Missing signals and absent crossings produce null values and fail. When multiple files share an analysis type, set the measurement's `analysis` to the exact filename.
