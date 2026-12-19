Run `python3 benchmarks/smic_bench/run_bench.py --output results --trace-dir traces`
in a writable working directory with Spectre on PATH and configured models available.
Each v1 task has one fixed candidate and one simulation. The external bias is 0.52 V.
A large inductor closes DC feedback to the negative input. Its shunt capacitor
grounds that input for AC. Gain uses the 1 Hz response to unit AC excitation.
UGB uses log-frequency interpolation of the first descending 0 dB crossing.
PM is 180° plus the unwrapped phase there. Transient peak-to-peak is measured
over 100 ns with a 1 µV step. This diagnostic uses the AC fixture, not a
closed-loop settling test. Missing crossings or malformed PSF yield measurement
failure. Unknown error counts are null. Only aggregate metrics leave temporary
simulation directories. The v1 limits are local benchmark targets.
