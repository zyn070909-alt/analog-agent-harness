import argparse, cmath, json, math, re, subprocess, sys, tempfile, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE.parent))
from records import report, trace


def deck(t):
    models = json.loads((ROOT / t["pdk_config_relpath"]).read_text())["spectre"][
        "model_includes"
    ]
    model = next(x for x in models if x.get("section") == t["corner"])
    suffix = "12ll" if t["pdk_kind"] == "smic55" else "12"
    two = t["track"] == "miller2"
    x = "x" if two else "out"
    a, b = ("fb", "in") if two else ("in", "fb")
    extra = (
        f"""MP3 (out x dd dd) p{suffix} w=48u l=0.5u
MN4 (out bias 0 0) n{suffix} w=24u l=0.5u
CC (x out) capacitor c=2p"""
        if two
        else ""
    )
    header = f"""simulator lang=spectre
include "{model['path']}" section={t['corner']}
opts options temp={t['temp_c']}
VD (dd 0) vsource dc={t['vdd_v']}
"""
    if t["track"] == "cascode_mirror":
        return header + """IR (dd ref) isource dc=10u
MR (a a 0 0) n12 w=12u l=1u
MC (ref ref a 0) n12 w=12u l=1u
MO (b a 0 0) n12 w=12u l=1u
MX (out ref b 0) n12 w=12u l=1u
VO (out 0) vsource dc=0.8
save out VO:p VD:p
sweep dc dev=VO param=dc start=0 stop=1.2 step=0.01
"""
    if t["track"] == "ldo_basic":
        return header + f"""VR (ref 0) vsource dc=0.8
VB (bias 0) vsource dc=0.48
MT (s bias 0 0) n12 w=4u l=0.5u
MA (a out s 0) n12 w=10u l=0.5u
MB (gate ref s 0) n12 w=10u l=0.5u
ML (a a dd dd) p12 w=6u l=0.5u
MM (gate a dd dd) p12 w=6u l=0.5u
MP (out gate dd dd) p12 w=50u l=0.5u
VS (out load) vsource dc=0
IL (load 0) isource dc=10u type=pulse val0=10u val1=100u delay=1u rise=10n fall=10n width=5u period=10u
CL (out 0) capacitor c={t['load_pf']}p
save out VD:p VS:p
op dc
tran tran stop=4u maxstep=2n
"""
    core = f"""MN1 (d {a} s 0) n{suffix} w=12u l=0.5u
MN2 ({x} {b} s 0) n{suffix} w=12u l=0.5u
MN3 (s bias 0 0) n{suffix} w=8u l=0.5u
MP1 (d d dd dd) p{suffix} w=8u l=0.5u
MP2 ({x} d dd dd) p{suffix} w=8u l=0.5u
{extra}"""
    if t["track"] == "folded_cascode":
        core = """VP (pb 0) vsource dc=0.65
VC (pc 0) vsource dc=0.35
MN1 (a in s 0) n12 w=12u l=0.5u
MN2 (b fb s 0) n12 w=12u l=0.5u
MT (s bias 0 0) n12 w=8u l=0.5u
MP1 (a pb dd dd) p12 w=16u l=0.5u
MP2 (b pb dd dd) p12 w=16u l=0.5u
MF1 (d pc a dd) p12 w=24u l=0.5u
MF2 (out pc b dd) p12 w=24u l=0.5u
ML1 (d d 0 0) n12 w=8u l=0.5u
ML2 (out d 0 0) n12 w=8u l=0.5u"""
    return header + f"""VB (bias 0) vsource dc=0.52
VI (in 0) vsource dc=0.7 mag=1 type=pulse val0=0.7 val1=0.700001 delay=1n rise=1n fall=1n width=1u period=2u
LF (out fb) inductor l=1G
CF (fb 0) capacitor c=1
{core}
CL (out 0) capacitor c={t['load_pf']}p
save out VD:p
op dc
ac ac start=1 stop=10G dec=40
tran tran stop=100n maxstep=1n
"""


def signal(file, key):
    data = file.read_text().split("\nVALUE\n")[1]
    if "\nEND" not in data:
        raise ValueError("incomplete PSF")
    for line in data.splitlines():
        if line.startswith('"' + key + '" '):
            parts = line.split('"')[-1].strip()
            if parts.startswith("("):
                yield complex(*map(float, parts.strip("()").split()))
            else:
                yield float(parts.split()[0])


def metrics(raw):
    dc = raw / "op.dc"
    ac = raw / "ac.ac"
    points = list(zip(signal(ac, "freq"), signal(ac, "out")))
    gain = 20 * math.log10(abs(points[0][1]))
    phase = math.degrees(cmath.phase(points[0][1]))
    for (f, z), (g, w) in zip(points, points[1:]):
        delta = math.degrees(cmath.phase(w / z))
        if abs(z) >= 1 > abs(w):
            k = math.log(abs(z)) / math.log(abs(z / w))
            ugb = f * (g / f) ** k
            pm = 180 + phase + k * delta
            break
        phase += delta
    else:
        raise ValueError("no unity crossing")
    wave = list(signal(raw / "tran.tran.tran", "out"))
    return dict(
        dc_gain_db=gain,
        ugb_mhz=ugb / 1e6,
        pm_deg=pm,
        vout_v=next(signal(dc, "out")),
        idd_ua=-1e6 * next(signal(dc, "VD:p")),
        tran_pp_v=max(wave) - min(wave),
    )


def mirror_metrics(raw):
    sweep = raw / "sweep.dc"
    volts = list(signal(sweep, "out"))
    currents = [-i for i in signal(sweep, "VO:p")]
    refs = [-i for i in signal(sweep, "VD:p")]
    if not len(volts) == len(currents) == len(refs) == 121:
        raise ValueError("incomplete sweep")
    errors = [100 * abs(i / r - 1) for i, r in zip(currents, refs)]
    # Minimum voltage maintaining 5% matching through the rest of the sweep.
    start = max((i for i, e in enumerate(errors) if e > 5), default=-1) + 1
    return dict(
        error_pct=errors[80],
        rout_Mohm=1e-6 * (volts[81] - volts[79]) / (currents[81] - currents[79]),
        compliance_v=volts[start] if start < len(volts) else None,
    )


def ldo_metrics(raw):
    dc = raw / "op.dc"
    tran = raw / "tran.tran.tran"
    times = list(signal(tran, "time"))
    volts = list(signal(tran, "out"))
    if len(times) != len(volts) or times[-1] < 3.999e-6:
        raise ValueError("incomplete load step")
    wave = [(t, v) for t, v in zip(times, volts) if t >= 1e-6]
    # First sample after the last excursion outside the 1% target band.
    last = max((i for i, (_, v) in enumerate(wave) if abs(v - 0.8) > 0.008), default=-1)
    settled = wave[last + 1][0] if last + 1 < len(wave) else None
    values = [v for _, v in wave]
    return dict(
        vout_v=next(signal(dc, "out")),
        iq_ua=1e6 * (-next(signal(dc, "VD:p")) - next(signal(dc, "VS:p"))),
        ripple_mv=1000 * (max(values) - min(values)),
        settling_ns=(0 if last == -1 else 1e9 * (settled - 1e-6)) if settled else None,
    )


def check(values, limits):
    margins = {}
    for key, bounds in limits.items():
        v = values[key]
        if v is None:
            return key + " not reached", -1
        if not math.isfinite(v):
            raise ValueError(key)
        for op, x in bounds.items():
            if op == "eq" and v == x:
                continue
            margins[key + " " + op] = {"min": v - x, "max": x - v, "eq": -abs(v - x)}[
                op
            ] / (abs(x) or 1)
    return min(margins.items(), key=lambda p: p[1]) if margins else ("equal", 0)


def simulate(t, work):
    (work / "input.scs").write_text(deck(t))
    p = subprocess.run(
        ["spectre", "input.scs", "-format", "psfascii", "-raw", "raw"],
        cwd=work,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        errors="replace",
        timeout=t["budget"]["timeout_s"],
    )
    counts = re.findall(r"completes with (\d+) error", p.stdout)
    errors = int(counts[-1]) if counts else None
    if p.returncode or errors != 0:
        return (
            (
                "convergence"
                if re.search(
                    r"failed to converge|no convergence|convergence difficulties|SPECTRE-16080",
                    p.stdout,
                    re.I,
                )
                else "environment"
            ),
            errors,
            {},
        )
    try:
        extract = {"cascode_mirror": mirror_metrics, "ldo_basic": ldo_metrics}.get(
            t["track"], metrics
        )
        values = extract(work / "raw")
        values["spectre_errors"] = errors
        key, m = check(values, t["limits"])
        return (
            ("pass" if m >= 0 else "spec"),
            errors,
            dict(metrics=values, worst_margin=f"{key} {m:+.2%}"),
        )
    except (ValueError, IndexError, StopIteration, ArithmeticError, OSError):
        return "measurement", errors, {}


def run(t, traces):
    start = time.time_ns()
    before = start
    status, errors, details = "environment", None, {}
    try:
        with tempfile.TemporaryDirectory(dir=".") as d:
            before = time.time_ns()
            status, errors, details = simulate(t, Path(d))
    except (OSError, subprocess.TimeoutExpired, ValueError, KeyError, StopIteration):
        pass
    end = time.time_ns()
    trace(
        traces,
        t["id"],
        start,
        "spectre",
        None if status == "pass" else status,
        (before, end),
    )
    return dict(
        task=t["id"],
        status=status,
        worst_margin=details.get("worst_margin", "—"),
        trials=1,
        seconds=round((end - start) / 1e9, 3),
        spectre_errors=errors,
        metrics=details.get("metrics"),
    )


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--trace-dir", type=Path, default=Path("traces"))
    p.add_argument("--output", type=Path, default=Path("results"))
    args = p.parse_args()
    rows = [
        run(json.loads(f.read_text()), args.trace_dir)
        for f in sorted((HERE / "tasks").glob("*.json"))
    ]
    passed = sum(r["status"] == "pass" for r in rows)
    report(
        args.output,
        "scoreboard",
        dict(passed=passed, total=len(rows), runs=rows),
        [{k: v for k, v in r.items() if k != "metrics"} for r in rows],
    )
    md = args.output / "scoreboard.md"
    md.write_text(
        f"# SMIC Spectre benchmark — {passed}/{len(rows)} passed\n\nTT, 27 °C, 1.2 V. Margins relative to each nonzero limit.\n\n"
        + md.read_text()
    )
    with md.open("a") as out:
        out.write("\n| Task | Metric | Value | Limits |\n|---|---|---:|---|\n")
        for row in rows:
            limits = json.loads((HERE / "tasks" / (row["task"] + ".json")).read_text())["limits"]
            for key, value in (row["metrics"] or {}).items():
                bounds = ", ".join(f"{op} {x}" for op, x in limits.get(key, {}).items())
                out.write(f"| {row['task']} | {key} | {value if value is not None else 'not reached'} | {bounds or 'diagnostic'} |\n")
    print(md.read_text())


if __name__ == "__main__":
    main()
