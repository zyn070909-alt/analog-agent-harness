Run `python3 benchmarks/smic_bench/run_bench.py --output results --trace-dir traces`
in a writable working directory with Spectre on PATH and configured models available.
Each v1 task has one fixed candidate and one simulation. The OTA5 and Miller2 external bias is 0.52 V.
For amplifier tasks (1 pF load), a large inductor closes DC feedback to the negative input. Its shunt capacitor
grounds that input for AC. Gain uses the 1 Hz response to unit AC excitation.
UGB uses log-frequency interpolation of the first descending 0 dB crossing.
PM is 180° plus the unwrapped phase there. Transient peak-to-peak is measured
over 100 ns with a 1 µV step. This diagnostic uses the AC fixture, not a
closed-loop settling test. Missing crossings or malformed PSF yield measurement
failure. Unknown error counts are null. Only aggregate metrics leave temporary
simulation directories. The v1 limits are local benchmark targets.

The folded cascode uses an NMOS differential pair, PMOS folding devices and
an NMOS mirror load. It uses the same amplifier measurements, with a 40 dB
gain floor. The following two DC fixtures use different measurements.

* The NMOS cascode mirror uses a 10 µA reference. Sweep the output from 0 to
  1.2 V in 10 mV steps. At 0.8 V, report absolute percentage mismatch and
  the central difference ΔV/ΔI in MΩ using 0.79 and 0.81 V. Compliance is
  the lowest sampled voltage maintaining ≤5% mismatch up to 1.2 V.
* The unity-feedback PMOS LDO targets 0.8 V with 100 pF. Subtract the sensed
  10 µA DC load current from supply current to obtain Iq. At 1 µs, ramp the
  load to 100 µA in 10 ns. Report peak-to-peak output from 1 to 4 µs and the
  time from ramp onset until the output stays within ±8 mV of target.
  Zero means no sampled excursion. An unreached target fails the task.
