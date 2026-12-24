pub(crate) mod pvt;
use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Deck {
    netlist: Option<String>,
    netlist_path: Option<String>,
    pdk_config_path: Option<String>,
    corner: Option<String>,
    temp_c: Option<f64>,
    #[serde(default)]
    include_oppoint_info: bool,
}
#[derive(Deserialize)]
struct Config {
    model_includes: Vec<Model>,
    temp_c: Option<f64>,
}
#[derive(Deserialize)]
struct Model {
    path: String,
    section: Option<String>,
}

fn prepare(root: &Path, a: &Deck, body: &str) -> Result<String> {
    let mut deck = String::from("simulator lang=spectre\n");
    let mut temp = a.temp_c;
    if let Some(path) = &a.pdk_config_path {
        let cfg: Value = serde_json::from_str(&read(&input(root, Path::new(path))?)?)
            .map_err(|e| e.to_string())?;
        let cfg: Config = serde_json::from_value(cfg.get("spectre").unwrap_or(&cfg).clone())
            .map_err(|e| e.to_string())?;
        temp = temp.or(cfg.temp_c);
        for model in cfg.model_includes {
            let path = root.join(model.path);
            if path.to_string_lossy().contains(['"', '\n', '\r', '\\']) {
                return Err("Invalid model path".into());
            }
            deck += &format!("include \"{}\"", path.display());
            if let Some(s) = model.section {
                let section = if matches!(s.as_str(), "tt" | "ff" | "ss" | "fs" | "sf") {
                    a.corner.as_ref().unwrap_or(&s)
                } else {
                    &s
                };
                if section.is_empty() || !section.bytes().all(identifier_byte) {
                    return Err("Invalid model section".into());
                }
                deck += &format!(" section={section}");
            }
            deck.push('\n');
        }
    } else if a.corner.is_some() {
        return Err("corner requires pdk_config_path".into());
    }
    deck += body;
    deck += "\nsimulator lang=spectre\n";
    if let Some(t) = temp {
        deck += &format!("agentTemp options temp={t}\n")
    }
    if a.include_oppoint_info {
        let mut dc = false;
        let mut info = false;
        for line in body.lines() {
            let line = line_comment(line).0.to_ascii_lowercase();
            let mut words = line.split_whitespace();
            words.next();
            match words.next() {
                Some("dc") if !line.contains("start=") => dc = true,
                Some("info") if line.contains("what=oppoint") && line.contains("where=rawfile") => {
                    info = true
                }
                _ => (),
            }
        }
        if !dc {
            deck += "dcOp dc\n"
        }
        if !info {
            deck += "dcOpInfo info what=oppoint where=rawfile\n"
        }
    }
    Ok(deck)
}
pub(crate) fn run(ssh: Option<&str>, project: Option<&str>, a: Deck) -> Result<Value> {
    simulate(ssh, project, a, None)
}
fn simulate(
    ssh: Option<&str>,
    project: Option<&str>,
    a: Deck,
    corner: Option<&pvt::Corner>,
) -> Result<Value> {
    let root = project_root(ssh, project)?;
    let dir = run_dir(&root, "spectre_custom")?;
    let dest = dir.join("input.scs");
    let body = match (&a.netlist, &a.netlist_path) {
        (Some(s), None) if !s.trim().is_empty() => {
            crate::eda_flow::stage_inline(&root, s, &dest)?;
            read(&dest)?
        }
        (None, Some(p)) => {
            stage_spectre_netlist(&root, &input(&root, Path::new(p))?, &dest, None)?;
            read(&dest)?
        }
        _ => return Err("Supply exactly one netlist or netlist_path".into()),
    };
    let body = if let Some(c) = corner {
        pvt::supply(&body, c)?
    } else {
        body
    };
    write(&dest, &prepare(&root, &a, &body)?)?;
    let code = execute(
        &dir,
        "console.log",
        Instant::now() + Duration::from_secs(120),
        if Path::new(SPECTRE).is_file() {
            SPECTRE
        } else {
            "spectre"
        },
        &[
            "-64",
            "input.scs",
            "-format",
            "psfascii",
            "-raw",
            "psf",
            "+log",
            "spectre.log",
        ],
    )?;
    let log = ["spectre.log", "console.log"]
        .iter()
        .find_map(|f| {
            project_file(&root, &dir.join(f))
                .and_then(|p| read(&p))
                .ok()
        })
        .unwrap_or_default();
    let counts = simulation_counts(&log).ok();
    let psf = relative(&root, &dir.join("psf"));
    let files = files(&root, psf.to_str().unwrap()).unwrap_or_default();
    let tail = log.lines().rev().take(30).collect::<Vec<_>>();
    Ok(json!({
        "ok":code==0&&matches!(counts,Some((0,_))),
        "run_dir": relative(&root,&dir),
        "psf_dir": psf,
        "exit_code": code,
        "spectre_errors": counts.map(|c|c.0),
        "spectre_warnings": counts.map(|c|c.1),
        "log_tail": tail.into_iter().rev().collect::<Vec<_>>().join("\n"),
        "available_analyses": files.keys().collect::<Vec<_>>()
    }))
}

fn files(root: &Path, dir: &str) -> Result<BTreeMap<String, PathBuf>> {
    let mut result = BTreeMap::new();
    for item in fs::read_dir(project_dir(root, dir)?).map_err(|e| e.to_string())? {
        let item = item.map_err(|e| e.to_string())?;
        let name = item.file_name().to_string_lossy().into_owned();
        if name != "logFile" && item.path().is_file() {
            result.insert(name, project_file(root, &item.path())?);
        }
    }
    Ok(result)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Points {
    psf_dir: String,
}
type Fields = BTreeMap<String, f64>;
fn parse_op(text: &str, devices: &mut BTreeMap<String, (String, Fields)>) {
    let mut types: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut model = "";
    let mut lines = text.lines().map(str::trim);
    for line in lines.by_ref() {
        if line == "VALUE" {
            break;
        }
        let mut parts = line.split_whitespace();
        let key = parts.next().unwrap_or("").trim_matches('"');
        match parts.next() {
            Some("STRUCT(") => model = key,
            Some("FLOAT" | "INT" | "LONG" | "DOUBLE" | "STRING") => types
                .entry(model)
                .or_default()
                .push(key.to_ascii_lowercase()),
            _ => (),
        }
    }
    while let Some(line) = lines.next() {
        let mut parts = line.split_whitespace();
        let name = parts.next().unwrap_or("").trim_matches('"');
        let ty = parts.next().unwrap_or("").trim_matches('"');
        if let Some(keys) = types.get(ty) {
            let fields = devices
                .entry(name.into())
                .or_insert_with(|| (ty.into(), Fields::new()));
            for (k, v) in keys.iter().zip(
                parts
                    .chain(lines.by_ref().flat_map(str::split_whitespace))
                    .skip_while(|s| *s == "("),
            ) {
                if let Some(x) = finite(v.trim_matches(['(', ')'])) {
                    fields.1.insert(k.clone(), x);
                }
            }
        } else if let Some((dev, key)) = name.rsplit_once(':') {
            if let Some(x) = finite(parts.next().unwrap_or(ty)) {
                devices
                    .entry(dev.into())
                    .or_default()
                    .1
                    .insert(key.to_ascii_lowercase(), x);
            }
        }
    }
}
fn summarize(devices: BTreeMap<String, (String, Fields)>) -> Value {
    let mut rows = vec![];
    let mut bad = vec![];
    for (name, (model, f)) in devices {
        let get = |k: &str| f.get(k).copied();
        if !f.contains_key("vgs") && !f.contains_key("vdsat") {
            continue;
        }
        let diff = |a: &str, b: &str| Some(get(a)?.abs() - get(b)?.abs());
        let margin = diff("vds", "vdsat");
        let region = get("region").map(|r| r as i32);
        let label = match region {
            Some(0) => "cutoff",
            Some(1) => "triode",
            Some(2) => "saturation",
            Some(3) => "subthreshold",
            Some(4) => "breakdown",
            _ => "unknown",
        };
        if region != Some(2) || margin.is_some_and(|m| m < 0.) {
            bad.push(name.clone())
        }
        rows.push(json!({
            "instance":name,
            "model": model,
            "region": region,
            "region_label": label,
            "id_ua": get("ids").or(get("id")).map(|v|v*1e6),
            "gm_ms": get("gm").map(|v|v*1e3),
            "gds_us": get("gds").map(|v|v*1e6),
            "vgs_v": get("vgs"),
            "vds_v": get("vds"),
            "vth_v": get("vth"),
            "vdsat_v": get("vdsat"),
            "overdrive_v": diff("vgs","vth"),
            "saturation_margin_v": margin,
            "gm_ro": get("gm").zip(get("gds")).filter(|(_,d)|*d>0.).map(|(g,d)|g/d)
        }));
    }
    json!({"total_device_count":rows.len(),"devices":rows,"out_of_saturation":bad})
}
pub(crate) fn op(ssh: Option<&str>, project: Option<&str>, a: Points) -> Result<Value> {
    let mut devices = BTreeMap::new();
    for (name, path) in files(&project_root(ssh, project)?, &a.psf_dir)? {
        if name.ends_with(".info") || name.to_lowercase().contains("oppoint") {
            parse_op(&read(&path)?, &mut devices)
        }
    }
    Ok(summarize(devices))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    psf_dir: String,
    measurements: Vec<Metric>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[derive(Clone)]
struct Metric {
    name: String,
    kind: String,
    signal: String,
    ref_signal: Option<String>,
    target_freq_hz: Option<f64>,
    threshold_v: Option<f64>,
    settle_band_pct: Option<f64>,
    start_time_s: Option<f64>,
    op: Option<String>,
    limit: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    analysis: Option<String>,
}
type Sample = (f64, f64, f64);
type Waves = BTreeMap<String, Vec<Sample>>;
fn waves(text: &str, ext: &str) -> Result<Waves> {
    let mut waves = Waves::new();
    let mut x = 0.;
    for line in psf_values(text)? {
        let Some((key, tail)) = line.strip_prefix('"').and_then(|l| l.split_once('"')) else {
            continue;
        };
        let mut numbers = tail
            .split_whitespace()
            .filter_map(|s| finite(s.trim_matches(['(', ')'])));
        let Some(v) = numbers.next() else { continue };
        if (ext == "ac" && key == "freq") || (ext == "tran" && key == "time") {
            x = v;
            continue;
        }
        waves
            .entry(key.into())
            .or_default()
            .push((x, v, numbers.next().unwrap_or(0.)));
    }
    Ok(waves)
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn crossings(w: &[Sample], level: f64, rising: bool) -> impl Iterator<Item = f64> + '_ {
    w.windows(2).filter_map(move |p| {
        let [(x, a, _), (y, b, _)] = [p[0], p[1]];
        (if rising {
            a < level && b >= level
        } else {
            a > level && b <= level
        })
        .then(|| lerp(x, y, (level - a) / (b - a)))
    })
}
fn range(w: &[Sample]) -> (f64, f64) {
    w.iter().fold(
        (f64::INFINITY, f64::NEG_INFINITY),
        |(lo, hi), &(_, y, _)| (lo.min(y), hi.max(y)),
    )
}
fn ac(m: &Metric, w: &[Sample], reference: Option<&[Sample]>) -> Option<(f64, &'static str)> {
    let mut prev = 0.;
    let mut points = vec![];
    for (i, &(x, r, j)) in w.iter().enumerate() {
        let (a, b) = if let Some(v) = reference {
            let (f, a, b) = *v.get(i)?;
            if f != x {
                return None;
            }
            (a, b)
        } else {
            (1., 0.)
        };
        let db = 20. * (r.hypot(j) / a.hypot(b)).log10();
        let phase = (j.atan2(r) - b.atan2(a)).to_degrees();
        prev += (phase - prev + 180.).rem_euclid(360.) - 180.;
        if !db.is_finite() {
            return None;
        }
        points.push((x, db, prev));
    }
    let &(x0, g0, _) = points.first()?;
    if m.kind == "ac_gain_db" {
        let f = m.target_freq_hz.unwrap_or(x0);
        if f == x0 {
            return Some((g0, "dB"));
        }
        for p in points.windows(2) {
            let (x, a, _) = p[0];
            let (y, b, _) = p[1];
            if x < f && f <= y {
                return Some((
                    lerp(
                        a,
                        b,
                        if x > 0. {
                            (f / x).ln() / (y / x).ln()
                        } else {
                            f / y
                        },
                    ),
                    "dB",
                ));
            }
        }
        return None;
    }
    let target = match m.kind.as_str() {
        "ac_bw_3db_hz" => g0 - 3.,
        "ac_ugb_hz" | "ac_pm_deg" => 0.,
        _ => return None,
    };
    for p in points.windows(2) {
        let (x, a, u) = p[0];
        let (y, b, v) = p[1];
        if a >= target && b <= target && a > b {
            let t = (target - a) / (b - a);
            return Some(if m.kind == "ac_pm_deg" {
                (180. + lerp(u, v, t), "deg")
            } else {
                (if x > 0. { x * (y / x).powf(t) } else { t * y }, "Hz")
            });
        }
    }
    None
}
fn evaluate(m: &Metric, data: &Waves) -> Option<(f64, &'static str)> {
    let wave = |key: &str| {
        let v = data.get(key)?.as_slice();
        Some(&v[v.partition_point(|p| p.0 < m.start_time_s.unwrap_or(f64::NEG_INFINITY))..])
    };
    let w = wave(&m.signal)?;
    let first = w.first()?.1;
    let reference = match &m.ref_signal {
        Some(s) => Some(wave(s)?),
        None => None,
    };
    if m.kind.starts_with("ac_") {
        return ac(m, w, reference);
    }
    let (lo, hi) = range(w);
    let mid = m.threshold_v.unwrap_or((lo + hi) / 2.);
    Some(match m.kind.as_str() {
        "dc_node" => (first, "V"),
        "dc_supply_current" => (first.abs(), "A"),
        "tran_vpp" | "tran_ripple_v" => (hi - lo, "V"),
        "tran_osc_freq_hz" => {
            let mut rises = crossings(w, mid, true);
            let t = rises.next()?;
            let mut n = 0;
            let mut last = t;
            for x in rises {
                last = x;
                n += 1
            }
            (n as f64 / (last - t), "Hz")
        }
        "tran_delay_s" => {
            let r = reference?;
            let (a, b) = range(r);
            let level = m.threshold_v.unwrap_or((a + b) / 2.);
            let edge = |v: &[Sample], level, t| {
                [true, false]
                    .into_iter()
                    .filter_map(|up| crossings(v, level, up).find(|x| *x >= t))
                    .min_by(f64::total_cmp)
            };
            let t = edge(r, level, f64::NEG_INFINITY)?;
            (edge(w, mid, t)? - t, "s")
        }
        "tran_rise_time_s" | "tran_fall_time_s" => {
            let up = m.kind == "tran_rise_time_s";
            let a = lerp(lo, hi, 0.1);
            let b = lerp(lo, hi, 0.9);
            let t = crossings(w, if up { a } else { b }, up).next()?;
            (
                crossings(w, if up { b } else { a }, up).find(|x| *x > t)? - t,
                "s",
            )
        }
        "tran_slew_rate_v_us" => (
            w.windows(2)
                .filter(|p| p[1].0 > p[0].0)
                .map(|p| (p[1].1 - p[0].1).abs() / (p[1].0 - p[0].0))
                .max_by(f64::total_cmp)?
                * 1e-6,
            "V/us",
        ),
        "tran_settling_time_s" => {
            let y = w.last()?.1;
            let band = m.settle_band_pct.unwrap_or(1.) * y.abs() / 100.;
            let t = match w.iter().rposition(|p| (p.1 - y).abs() > band) {
                None => w[0].0,
                Some(i) => {
                    let (x, a, _) = w[i];
                    let (z, b, _) = *w.get(i + 1)?;
                    lerp(x, z, (y + (a - y).signum() * band - a) / (b - a))
                }
            };
            (t - w[0].0, "s")
        }
        _ => return None,
    })
}
fn report(m: &Metric, data: &Waves) -> Result<Value> {
    let measured = evaluate(m, data).filter(|p| p.0.is_finite());
    let margin = match m.op.as_deref() {
        None if m.limit.is_none() && m.min.is_none() && m.max.is_none() => None,
        Some(">=") | Some("<=") => {
            let l = m.limit.ok_or("Missing limit")?;
            measured.map(|(v, _)| {
                if m.op.as_deref() == Some(">=") {
                    v - l
                } else {
                    l - v
                }
            })
        }
        Some("between") => {
            let (a, b) = m
                .min
                .zip(m.max)
                .filter(|(a, b)| a <= b)
                .ok_or("Expected min <= max")?;
            measured.map(|(v, _)| (v - a).min(b - v))
        }
        _ => return Err("Invalid limit or operator".into()),
    };
    Ok(
        json!({"name":m.name,"value":measured.map(|p|p.0),"unit":measured.map(|p|p.1),"passed":measured.is_some()&&margin.is_none_or(|v|v>=0.),"margin":margin}),
    )
}
pub(crate) fn measure(ssh: Option<&str>, project: Option<&str>, a: Request) -> Result<Value> {
    let files = files(&project_root(ssh, project)?, &a.psf_dir)?;
    let mut cache = BTreeMap::new();
    let mut rows = vec![];
    if a.measurements.is_empty() {
        return Err("No measurements".into());
    }
    for m in a.measurements {
        let (ext, _) = m.kind.split_once('_').ok_or("Invalid metric")?;
        let mut matching = files.iter().filter(|(name, _)| {
            name.ends_with(&format!(".{ext}")) && m.analysis.as_ref().is_none_or(|n| n == *name)
        });
        let (name, path) = matching
            .next()
            .ok_or_else(|| format!("Missing {ext} analysis"))?;
        if matching.next().is_some() {
            return Err(format!("Specify analysis filename for {}", m.name));
        }
        if !cache.contains_key(name) {
            cache.insert(name, waves(&read(path)?, ext)?);
        }
        rows.push(report(&m, &cache[name])?);
    }
    Ok(json!({"all_passed":rows.iter().all(|r|r["passed"]==true),"metrics":rows}))
}
pub(crate) fn schemas() -> Vec<Value> {
    let string = json!({"type":"string"});
    let number = json!({"type":"number"});
    let tool = |name: &str, desc: &str, required: Value, props: Value| {
        json!({
            "type":"function",
            "function":{"name":name,"description":desc,"parameters":{
                "type":"object","additionalProperties":false,"required":required,"properties":props
            }}
        })
    };
    let metric = json!({
        "type":"object","additionalProperties":false,"required":["name","kind","signal"],
        "properties":{
            "name":string,"signal":string,"ref_signal":string,"analysis":string,
            "target_freq_hz":number,"threshold_v":number,"settle_band_pct":number,"start_time_s":number,
            "op":{"enum":[">=","<=","between"],"type":"string"},"limit":number,"min":number,"max":number,
            "kind":{"type":"string","enum":[
                "dc_node","dc_supply_current","ac_gain_db","ac_bw_3db_hz","ac_ugb_hz","ac_pm_deg",
                "tran_vpp","tran_delay_s","tran_rise_time_s","tran_fall_time_s","tran_slew_rate_v_us",
                "tran_settling_time_s","tran_osc_freq_hz","tran_ripple_v"
            ]}
        }
    });
    vec![
        tool("spectre_run_pvt_sweep","Run all corners and require metrics and documented MOS saturation. Defaults to tt/ss/ff with vdd overrides if declared.",json!(["pdk_config_path","measurements"]),json!({"netlist":string,"netlist_path":string,"pdk_config_path":string,"include_oppoint_info":{"type":"boolean"},"measurements":{"type":"array","items":metric},"corners":{"type":"array","items":{"type":"object","required":["name","corner","temp_c"],"properties":{"name":string,"corner":{"enum":["tt","ss","ff"]},"temp_c":number,"vdd_param":string,"vdd_v":number}}}})),
        tool("spectre_run_netlist",
            "Run exactly one inline Spectre deck or project-relative file in a fresh PSFASCII run. Optional project PDK JSON injects models and temperature.",
            json!([]),json!({
                "netlist":string,"netlist_path":string,"pdk_config_path":string,
                "corner":string,"temp_c":number,"include_oppoint_info":{"type":"boolean"}
            })),
        tool("spectre_extract_op_points",
            "Read MOS operating points, gain and saturation margins from a project PSFASCII directory.",
            json!(["psf_dir"]),json!({"psf_dir":string})),
        tool("spectre_measure_metrics",
            "Measure saved PSFASCII signals. Specify analysis filename if ambiguous. DC current in A, AC relative to optional reference, delay from first reference edge to next output edge, peak absolute slew in V/us, settling relative to window start. Missing data fails with null value.",
            json!(["psf_dir","measurements"]),json!({
                "psf_dir":string,"measurements":{"type":"array","minItems":1,"items":metric}
            }))
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires Spectre, PDK, and P0_VERIFICATION_JSON"]
    fn live_generic_deck() {
        let path = std::env::var("P0_VERIFICATION_JSON").unwrap();
        let config: Value = serde_json::from_str(&read(Path::new(&path)).unwrap()).unwrap();
        let project = Some(".");
        let result = run(
            None,
            project,
            serde_json::from_value(config["deck"].clone()).unwrap(),
        )
        .unwrap();
        println!("{result}");
        assert_eq!(result["ok"], true);
        let dir = &result["psf_dir"];
        if config["deck"]["include_oppoint_info"] == true {
            let points = op(
                None,
                project,
                Points {
                    psf_dir: dir.as_str().unwrap().into(),
                },
            )
            .unwrap();
            println!("{points}");
            assert!(points["total_device_count"].as_u64().unwrap() > 0);
        }
        let result = measure(
            None,
            project,
            Request {
                psf_dir: dir.as_str().unwrap().into(),
                measurements: serde_json::from_value(config["measurements"].clone()).unwrap(),
            },
        )
        .unwrap();
        println!("{result}");
        assert_eq!(result["all_passed"], true);
    }
    #[test]
    fn structured_and_flat_devices() {
        let mut d = BTreeMap::new();
        parse_op(
            r#"TYPE
"bsim4" STRUCT(
"unused" FLOAT DOUBLE
"vgs" FLOAT DOUBLE
"vth" FLOAT DOUBLE
"vds" FLOAT DOUBLE
"vdsat" FLOAT DOUBLE
"gm" FLOAT DOUBLE
"gds" FLOAT DOUBLE
"region" INT BYTE
)
VALUE
"X1.MP" "bsim4" (
nan
-1
-0.4
-0.7
-0.2
0.002
0.00001
2
)
"MN1:id" "I" 0.0001
"MN1:vgs" 1
"MN1:region" 1
"MN2:vds" 0.1
"MN2:vdsat" 0.2
"MN2:region" 2
END"#,
            &mut d,
        );
        let r = summarize(d);
        assert_eq!(r["total_device_count"], 3);
        assert_eq!(r["out_of_saturation"], json!(["MN1", "MN2"]));
        assert_eq!(r["devices"][0]["id_ua"], 100.);
        assert_eq!(r["devices"][0]["region_label"], "triode");
        let p = &r["devices"][2];
        assert_eq!(p["region_label"], "saturation");
        assert_eq!(p["overdrive_v"], 0.6);
        assert_eq!(p["gm_ro"], 200.);
    }
    fn metric(kind: &str) -> Metric {
        serde_json::from_value(json!({"name":kind,"kind":kind,"signal":"y"})).unwrap()
    }
    fn check(m: &Metric, data: &Waves, expected: f64) {
        let v = evaluate(m, data).unwrap().0;
        assert!(
            (v - expected).abs() < 1e-10,
            "{}: {v} vs {expected}",
            m.kind
        );
    }
    #[test]
    fn dc_and_limits() {
        let data = waves(
            "VALUE\n\"y\" \"I\" -0.002 PROP(\n\"units\" \"A\"\n)\nEND",
            "dc",
        )
        .unwrap();
        check(&metric("dc_node"), &data, -0.002);
        let mut m = metric("dc_supply_current");
        check(&m, &data, 0.002);
        m.op = Some(">=".into());
        m.limit = Some(0.003);
        assert_eq!(report(&m, &data).unwrap()["passed"], false);
        m.op = Some("<=".into());
        assert_eq!(report(&m, &data).unwrap()["margin"], 0.001);
        m.op = Some("between".into());
        m.min = Some(0.002);
        m.max = Some(0.003);
        assert_eq!(report(&m, &data).unwrap()["margin"], 0.);
        m.max = None;
        assert!(report(&m, &data).is_err());
    }
    #[test]
    fn ac_ratio_log_interpolation_and_phase() {
        let d = waves(
            r#"VALUE
"freq" 1
"y" (20 0)
"x" (2 0)
"freq" 100
"y" (0 -2)
"x" (2 0)
END"#,
            "ac",
        )
        .unwrap();
        for (k, v) in [
            ("ac_gain_db", 10.),
            ("ac_bw_3db_hz", 10f64.powf(0.3)),
            ("ac_ugb_hz", 100.),
            ("ac_pm_deg", 90.),
        ] {
            let mut m = metric(k);
            m.ref_signal = Some("x".into());
            m.target_freq_hz = Some(10.);
            check(&m, &d, v);
        }
    }
    #[test]
    fn transient_edges_window_and_settling() {
        let mut text = String::from("VALUE\n");
        for (i, y) in [0, 0, 2, 0, 2, 1, 1].iter().enumerate() {
            text += &format!("\"time\" {i}\n\"y\" {y}\n\"x\" {}\n", i.min(1));
        }
        let d = waves(&text, "tran").unwrap();
        for (k, v) in [
            ("tran_vpp", 2.),
            ("tran_rise_time_s", 0.8),
            ("tran_fall_time_s", 0.8),
            ("tran_slew_rate_v_us", 2e-6),
            ("tran_osc_freq_hz", 0.5),
            ("tran_settling_time_s", 4.99),
        ] {
            check(&metric(k), &d, v)
        }
        let mut m = metric("tran_delay_s");
        m.ref_signal = Some("x".into());
        check(&m, &d, 1.);
        let mut m = metric("tran_ripple_v");
        m.start_time_s = Some(4.);
        check(&m, &d, 1.);
        m.kind = "tran_osc_freq_hz".into();
        assert_eq!(report(&m, &d).unwrap()["passed"], false);
    }
    #[test]
    fn deck_options_and_paths() {
        let root = fs::canonicalize(".").unwrap();
        let a:Deck=serde_json::from_value(json!({"pdk_config_path":"configs/pdk_smic110.json","corner":"ss","temp_c":85,"include_oppoint_info":true})).unwrap();
        let deck = prepare(&root, &a, "bias dc\nmyInfo info what=oppoint where=rawfile").unwrap();
        assert!(deck.contains("section=ss\n") && deck.contains("temp=85"));
        assert!(!deck.contains("dcOp"));
        let deck = prepare(&root, &a, "").unwrap();
        assert!(deck.contains("dcOp dc\ndcOpInfo info"));
        assert!(files(&root, "../").is_err());
    }
}
