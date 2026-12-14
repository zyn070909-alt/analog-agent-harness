use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::process::{Command, Stdio};
use std::thread;

#[path = "opamp_oa/native.rs"]
mod native;
mod sizing;
pub use sizing::{size, SizingConstraints};

const DESIGN: &str = include_str!("opamp/design.json");
const RUN: &str = include_str!("opamp/run.sh");
const MARKER: &str = "\nic-agent-opamp-v1\n";

#[derive(Clone, Deserialize, Serialize)]
struct Design {
    cell: String,
    topology: String,
    ports: Vec<Port>,
    pdk_library: String,
    model_file_relative_to_library: String,
    corner: String,
    instances: Vec<Mos>,
    testbench: Testbench,
}

#[derive(Clone, Deserialize, Serialize)]
struct Port {
    name: String,
    direction: String,
}

#[derive(Clone, Deserialize, Serialize)]
struct Mos {
    name: String,
    cell: String,
    pins: BTreeMap<String, String>,
    w_um: f64,
    l_um: f64,
    fingers: u32,
    m: u32,
}

#[derive(Clone, Deserialize, Serialize)]
struct Testbench {
    vdd_v: f64,
    input_common_mode_v: f64,
    bias_reference_a: f64,
    load_f: f64,
    temperature_c: f64,
    ac_start_hz: f64,
    ac_stop_hz: f64,
    ac_points_per_decade: u32,
}

impl Design {
    fn netlist(&self) -> Result<String, String> {
        let mut netlist = String::new();
        for mos in &self.instances {
            let pins =
                ["D", "G", "S", "B"].map(|pin| match mos.pins.get(pin).map(String::as_str) {
                    Some("vss") => Ok("0"),
                    Some(net) => Ok(net),
                    None => Err(format!("{} has no {pin} pin in design.json", mos.name)),
                });
            let [drain, gate, source, body] = pins;
            writeln!(
                netlist,
                "{} ({} {} {} {}) {} w={}u l={}u nf={} m={}",
                mos.name,
                drain?,
                gate?,
                source?,
                body?,
                mos.cell,
                mos.w_um,
                mos.l_um,
                mos.fingers,
                mos.m,
            )
            .expect("writing to a String is infallible");
        }
        let tb = &self.testbench;
        write!(
            netlist,
            "VDD (vdd 0) vsource dc={vdd}
VINP (vinp 0) vsource dc={common_mode} mag=0.5
VINN (vinn 0) vsource dc={common_mode} mag=0.5 phase=180
IREF (vdd ibias) isource dc={bias:e}
CL (vout 0) capacitor c={load:e}
simulatorOptions options temp={temperature}
save vdd vinp vinn ibias vout tail mirror VDD:p
bias dc
openloop ac start={start:e} stop={stop:e} dec={dec}",
            vdd = tb.vdd_v,
            common_mode = tb.input_common_mode_v,
            bias = tb.bias_reference_a,
            load = tb.load_f,
            temperature = tb.temperature_c,
            start = tb.ac_start_hz,
            stop = tb.ac_stop_hz,
            dec = tb.ac_points_per_decade,
        )
        .expect("writing to a String is infallible");
        Ok(netlist)
    }
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn bound_project<'a>(
    ssh: Option<&str>,
    project: Option<&'a str>,
    native_oa: bool,
) -> Result<&'a str, String> {
    if ssh.is_some_and(|host| {
        host.is_empty()
            || host.starts_with('-')
            || host.chars().any(|c| c.is_control() || c.is_whitespace())
    }) {
        return Err("ssh must be an OpenSSH alias or destination".into());
    }
    if native_oa && project.is_none() {
        return Err("Native OA requires an explicitly bound project".into());
    }
    match (ssh, project) {
        (_, Some(path)) if !path.is_empty() && !path.chars().any(char::is_control) => Ok(path),
        (None, None) => Ok("."),
        (Some(_), None) => Err("A bound project is required for remote op amp design".into()),
        _ => Err("project must be a nonempty path without control characters".into()),
    }
}

/// Run the bundled SMIC55LLRF TT op amp on the selected execution host.
pub fn design(ssh: Option<&str>, project: Option<&str>, native_oa: bool) -> Result<Value, String> {
    let project = bound_project(ssh, project, native_oa)?;
    let design: Design = serde_json::from_str(DESIGN).map_err(|err| err.to_string())?;
    let netlist = design.netlist()?;
    let (mut receipt, sources) =
        simulate(ssh, project, &design, DESIGN, &netlist, native_oa).map_err(|err| err.reason)?;
    if native_oa {
        let run = receipt["run_dir"]
            .as_str()
            .ok_or("Missing Spectre run path")?;
        let oa = native::materialize(ssh, run, &design, &netlist, sources.as_deref());
        receipt["ok"] = oa["ok"].clone();
        receipt["native_oa"] = oa;
    }
    Ok(receipt)
}

struct SimulationFailure {
    run_dir: Option<String>,
    reason: String,
}

fn simulate(
    ssh: Option<&str>,
    project: &str,
    design: &Design,
    definition: &str,
    netlist: &str,
    native_oa: bool,
) -> Result<(Value, Option<String>), SimulationFailure> {
    let mut run_dir = None;
    let result = (|| {
        let mut input = String::new();
        for (name, value) in [
            ("project", project),
            ("pdk", &design.pdk_library),
            ("model_relative", &design.model_file_relative_to_library),
            ("corner", &design.corner),
            ("design", definition),
            ("netlist", netlist),
            ("native_oa", if native_oa { "yes" } else { "no" }),
        ] {
            writeln!(input, "{name}={}", shell_quote(value))
                .expect("writing to a String is infallible");
        }
        input.push_str(RUN);

        let mut command = Command::new("/usr/bin/timeout");
        command.args(["-k", "2s", "125s"]);
        if let Some(host) = ssh {
            command.args([
                "ssh",
                "-T",
                "-o",
                "BatchMode=yes",
                "-o",
                "ConnectTimeout=8",
                "-o",
                "ForwardX11=no",
                "--",
                host,
                "/usr/bin/timeout -k 2s 115s /bin/bash -s",
            ]);
        } else {
            command.args(["/bin/bash", "-s"]).env_remove("BASH_ENV");
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|err| format!("Cannot launch the Spectre runner: {err}"))?;
        let mut stdin = child.stdin.take().expect("runner stdin was piped");
        let writer = thread::spawn(move || stdin.write_all(input.as_bytes()));
        let output = child.wait_with_output();
        let sent = writer
            .join()
            .map_err(|_| "Spectre runner input writer panicked")?;
        let output = output.map_err(|err| format!("Cannot collect Spectre results: {err}"))?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        run_dir = stderr.lines().find_map(|line| {
            line.strip_prefix("ic-agent-opamp-run-dir ")
                .map(str::to_owned)
        });
        if !output.status.success() {
            return Err(format!(
                "Op amp run failed ({}): {}",
                output.status,
                stderr.trim()
            ));
        }
        sent.map_err(|err| format!("Cannot send Spectre runner input: {err}"))?;
        let stdout = String::from_utf8(output.stdout).map_err(|err| err.to_string())?;
        let (measurements, sources) = stdout
            .split_once("\nic-agent-opamp-oa-sources\n")
            .map_or((stdout.as_str(), None), |(measurements, sources)| {
                (measurements, Some(sources))
            });
        parse_receipt(measurements, design).map(|receipt| (receipt, sources.map(str::to_owned)))
    })();
    result.map_err(|reason| SimulationFailure { run_dir, reason })
}

#[derive(Default)]
pub(crate) struct AcPoint {
    pub(crate) hz: f64,
    pub(crate) vinp: Option<(f64, f64)>,
    pub(crate) vinn: Option<(f64, f64)>,
    pub(crate) vout: Option<(f64, f64)>,
}

pub(crate) struct AcSample {
    pub(crate) hz: f64,
    pub(crate) gain_db: f64,
    pub(crate) phase_deg: f64,
}

impl AcPoint {
    pub(crate) fn measure(&self) -> Result<AcSample, String> {
        let (Some((pr, pi)), Some((nr, ni)), Some((re, im))) = (self.vinp, self.vinn, self.vout)
        else {
            return Err(format!("Missing differential AC signals at {} Hz", self.hz));
        };
        let input_re = pr - nr;
        let input_im = pi - ni;
        let magnitude = re.hypot(im) / input_re.hypot(input_im);
        let db = 20.0 * magnitude.log10();
        if self.hz <= 0.0 || !db.is_finite() {
            return Err(format!("Invalid differential AC gain at {} Hz", self.hz));
        }
        Ok(AcSample {
            hz: self.hz,
            gain_db: db,
            phase_deg: (im.atan2(re) - input_im.atan2(input_re)).to_degrees(),
        })
    }
}

pub(crate) fn unwrap_phase(points: &mut [AcSample]) {
    // Start on the principal branch, then preserve continuity across ±180°.
    let mut previous = 0.0;
    for point in points {
        let step = (point.phase_deg - previous + 180.0).rem_euclid(360.0) - 180.0;
        point.phase_deg = previous + step;
        previous = point.phase_deg;
    }
}

pub(crate) fn crossing(points: &[AcSample], target_db: f64) -> Option<(f64, f64)> {
    points.windows(2).find_map(|pair| {
        let [left, right] = [&pair[0], &pair[1]];
        (left.gain_db > target_db && right.gain_db <= target_db).then(|| {
            let fraction = (target_db - left.gain_db) / (right.gain_db - left.gain_db);
            let hz = (left.hz.ln() + fraction * (right.hz.ln() - left.hz.ln())).exp();
            let phase_deg = left.phase_deg + fraction * (right.phase_deg - left.phase_deg);
            (hz, phase_deg)
        })
    })
}

fn number(input: &str) -> Result<f64, String> {
    input
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .ok_or_else(|| format!("Invalid Spectre numeric value {input:?}"))
}

fn parse_receipt(stdout: &str, design: &Design) -> Result<Value, String> {
    let (_, receipt) = stdout
        .split_once(MARKER)
        .ok_or("Missing Spectre result marker")?;
    let mut lines = receipt.lines();
    let (Some(host), Some(run), Some(spectre), Some(model)) =
        (lines.next(), lines.next(), lines.next(), lines.next())
    else {
        return Err("Incomplete Spectre result header".into());
    };
    let measurements = (|| {
        let mut bias = BTreeMap::new();
        let mut version = None;
        let mut points = Vec::new();
        let mut current: Option<AcPoint> = None;
        for line in lines {
            match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                ["version", value] => version = Some(value.trim_matches('"')),
                ["dc", key, value] => {
                    bias.insert(key.trim_matches('"'), number(value)?);
                }
                ["ac", "freq", hz] => {
                    if let Some(point) = current.take() {
                        points.push(point.measure()?);
                    }
                    current = Some(AcPoint {
                        hz: number(hz)?,
                        ..AcPoint::default()
                    });
                }
                ["ac", signal, re, im] => {
                    let point = current
                        .as_mut()
                        .ok_or("AC signal found before its frequency")?;
                    let value = Some((number(re)?, number(im)?));
                    match *signal {
                        "vinp" => point.vinp = value,
                        "vinn" => point.vinn = value,
                        "vout" => point.vout = value,
                        _ => return Err(format!("Unexpected AC signal {signal:?}")),
                    }
                }
                _ => return Err(format!("Unexpected Spectre result row {line:?}")),
            }
        }
        if let Some(point) = current {
            points.push(point.measure()?);
        }
        let tb = &design.testbench;
        let first = points.first().ok_or("Empty AC sweep")?;
        let (start_hz, low_db) = (first.hz, first.gain_db);
        let stop_hz = points.last().expect("nonempty AC sweep").hz;
        if points.len() < 2
            || (start_hz / tb.ac_start_hz - 1.0).abs() > 1e-6
            || (stop_hz / tb.ac_stop_hz - 1.0).abs() > 1e-6
            || points.windows(2).any(|p| p[0].hz >= p[1].hz)
        {
            return Err("Spectre AC sweep is incomplete or out of order".into());
        }
        let supply_a = -bias
            .remove("VDD:p")
            .ok_or("Missing Spectre supply current")?;
        for node in ["vdd", "vinp", "vinn", "ibias", "vout", "tail", "mirror"] {
            if !bias.contains_key(node) {
                return Err(format!("Missing Spectre DC bias voltage for {node}"));
            }
        }
        unwrap_phase(&mut points);
        let unity = crossing(&points, 0.0);
        Ok(json!({
            "spectre_version": version.ok_or("Missing Spectre PSF version")?,
            "dc": {"node_voltages_v": bias, "supply_current_a": supply_a},
            "ac": {
                "gain_at_start_db": low_db,
                "start_hz": start_hz,
                "stop_hz": stop_hz,
                "points": points.len(),
                "bandwidth_3db_hz": crossing(&points, low_db - 10.0 * 2.0_f64.log10())
                    .map(|(hz, _)| hz),
                "unity_gain_hz": unity.map(|(hz, _)| hz),
                "phase_margin_deg": unity.map(|(_, phase_deg)| 180.0 + phase_deg),
            },
        }))
    })()
    .map_err(|err: String| format!("Cannot measure Spectre run {run}: {err}"))?;
    Ok(json!({
        "ok": true,
        "host": host,
        "run_dir": run,
        "spectre": spectre,
        "pdk_library": design.pdk_library,
        "model_file": model,
        "corner": design.corner,
        "conditions": design.testbench,
        "measurements": measurements,
        "evidence": {
            "design": format!("{run}/design.json"),
            "netlist": format!("{run}/input.scs"),
            "log": format!("{run}/spectre.log"),
            "console": format!("{run}/console.log"),
            "dc_psf": format!("{run}/psf/bias.dc"),
            "ac_psf": format!("{run}/psf/openloop.ac"),
        },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipt_interpolates_unwrapped_differential_phase_at_unity_gain() {
        let mut design: Design = serde_json::from_str(DESIGN).unwrap();
        design.testbench.ac_start_hz = 1.0;
        design.testbench.ac_stop_hz = 1000.0;
        let mut output = format!("{MARKER}host\n/run\nspectre\n/model\nversion test\n");
        output.push_str("dc VDD:p -1e-5\n");
        for node in ["vdd", "vinp", "vinn", "ibias", "vout", "tail", "mirror"] {
            writeln!(output, "dc {node} 0.6").unwrap();
        }
        // A +90° differential input checks that output phase alone is insufficient.
        for (hz, magnitude, phase) in [
            (1.0, 10.0, 0.0_f64),
            (10.0, 2.0, -170.0),
            (1000.0, 0.5, -210.0),
        ] {
            let (im, re) = (phase + 90.0).to_radians().sin_cos();
            writeln!(
                output,
                "ac freq {hz}\nac vinp 0 0.5\nac vinn 0 -0.5\nac vout {} {}",
                magnitude * re,
                magnitude * im
            )
            .unwrap();
        }
        let receipt = parse_receipt(&output, &design).unwrap();
        let ac = &receipt["measurements"]["ac"];
        assert!((ac["unity_gain_hz"].as_f64().unwrap() - 100.0).abs() < 1e-9);
        assert!((ac["phase_margin_deg"].as_f64().unwrap() + 10.0).abs() < 1e-9);

        design.testbench.ac_stop_hz = 10.0;
        let (without_crossing, _) = output.rsplit_once("ac freq 1000").unwrap();
        let receipt = parse_receipt(without_crossing, &design).unwrap();
        let ac = &receipt["measurements"]["ac"];
        assert!(ac["unity_gain_hz"].is_null());
        assert!(ac["phase_margin_deg"].is_null());
    }
}
