use crate::eda_flow::{
    execute, input, project_file, project_root, read, relative, run_dir, simulation_counts,
    stage_spectre_netlist, write, SPECTRE,
};
use crate::opamp::{crossing, unwrap_phase, AcPoint};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

type Result<T> = std::result::Result<T, String>;
type Voltages = BTreeMap<String, f64>;
const DC_NODES: [&str; 7] = ["vout", "vdd", "vss", "out1", "mirror", "tail", "ibias"];

#[derive(Clone, Copy, Default, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Mode {
    #[default]
    DcAcOpamp,
    DcOnly,
    Raw,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SimArgs {
    pub(crate) netlist_path: String,
    pub(crate) pex_netlist_path: Option<String>,
    pub(crate) param_overrides: Option<BTreeMap<String, String>>,
    pub(crate) mode: Option<Mode>,
    pub(crate) timeout_secs: Option<u64>,
    #[serde(skip)]
    pub(crate) dc_signals: BTreeSet<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DiagnosisArgs {
    pre_dir: Option<String>,
    max_bias_shift_v: Option<f64>,
    drc_summary: Option<String>,
    layout_cell: Option<String>,
    pex_dir: String,
    post_dir: String,
    min_gain_db: Option<f64>,
    min_ugf_hz: Option<f64>,
    min_pm_deg: Option<f64>,
    max_idd_a: Option<f64>,
    target_vout_range: Option<[f64; 2]>,
    vdd_v: Option<f64>,
}

fn identifier_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

fn identifier_byte(byte: u8) -> bool {
    identifier_start(byte) || byte.is_ascii_digit()
}

// Return assignment boundaries outside strings and nested expressions.
fn assignments(text: &str) -> Result<Vec<(usize, &str, usize)>> {
    let bytes = text.as_bytes();
    let mut result = Vec::new();
    let mut brackets = Vec::new();
    let mut quote = None;
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if let Some(delimiter) = quote {
            if byte == b'\\' {
                index += 2;
                continue;
            }
            if byte == delimiter {
                quote = None;
            }
        } else {
            match byte {
                b'\'' | b'"' => quote = Some(byte),
                b'(' => brackets.push(b')'),
                b'[' => brackets.push(b']'),
                b'{' => brackets.push(b'}'),
                b')' | b']' | b'}' if brackets.pop() != Some(byte) => {
                    return Err("Unbalanced brackets in a parameter expression.".into());
                }
                _ if brackets.is_empty()
                    && identifier_start(byte)
                    && (index == 0 || bytes[index - 1].is_ascii_whitespace()) =>
                {
                    let start = index;
                    while index < bytes.len() && identifier_byte(bytes[index]) {
                        index += 1;
                    }
                    let end = index;
                    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
                        index += 1;
                    }
                    if bytes.get(index) == Some(&b'=') && bytes.get(index + 1) != Some(&b'=') {
                        result.push((start, &text[start..end], index + 1));
                        index += 1;
                    }
                    continue;
                }
                _ => {}
            }
        }
        index += 1;
    }
    if quote.is_some() || !brackets.is_empty() {
        return Err("Unbalanced quotes or brackets in a parameter expression.".into());
    }
    Ok(result)
}

fn line_comment(text: &str) -> (&str, &str) {
    let mut quote = None;
    let mut escaped = false;
    for (index, ch) in text.char_indices() {
        if escaped {
            escaped = false;
        } else if let Some(delimiter) = quote {
            escaped = ch == '\\';
            if ch == delimiter {
                quote = None;
            }
        } else if matches!(ch, '"' | '\'') {
            quote = Some(ch);
        } else if text[index..].starts_with("//") {
            return text.split_at(index);
        }
    }
    (text, "")
}

pub(crate) fn valid_parameter_name(name: &str) -> bool {
    name.bytes().next().is_some_and(identifier_start) && name.bytes().all(identifier_byte)
}

fn validate_overrides(overrides: &BTreeMap<String, String>) -> Result<()> {
    for (name, value) in overrides {
        if !valid_parameter_name(name) {
            return Err(format!("Invalid Spectre parameter name {name:?}."));
        }
        let value = value.trim();
        if value.is_empty()
            || value.bytes().any(|byte| byte.is_ascii_control())
            || value.contains([';', '\\'])
            || line_comment(value).0 != value
            || !assignments(value)?.is_empty()
        {
            return Err(format!(
                "Expected one Spectre expression for parameter {name:?}."
            ));
        }
    }
    Ok(())
}

fn patch_parameters(deck: &str, overrides: &BTreeMap<String, String>) -> Result<String> {
    let mut lines = deck.split_inclusive('\n').peekable();
    let mut output = String::new();
    let mut insert_at = None;
    let mut patched = BTreeSet::new();
    let mut depth = 0usize;
    let mut spectre = true;
    while let Some(line) = lines.next() {
        let (body, _) = line_comment(line.trim());
        let mut words = body.split_whitespace();
        let keyword = words.next().unwrap_or_default().to_ascii_lowercase();
        if insert_at.is_none() && !keyword.is_empty() && keyword != "simulator" {
            insert_at = Some((output.len(), spectre));
        }
        match keyword.as_str() {
            "simulator" => {
                spectre = !words.collect::<String>().eq_ignore_ascii_case("lang=spice");
            }
            "subckt" | ".subckt" => depth += 1,
            "ends" | ".ends" => depth = depth.saturating_sub(1),
            _ => {}
        }
        if keyword != "parameters" || depth != 0 || !spectre {
            output.push_str(line);
            continue;
        }
        let mut original = line.to_owned();
        let mut statement = String::new();
        let mut comments = Vec::new();
        let mut fragment = line;
        loop {
            let (body, comment) = line_comment(fragment.trim_end());
            if !comment.is_empty() {
                comments.push(comment.to_owned());
            }
            let body = body.trim_end();
            if let Some(prefix) = body.strip_suffix('\\') {
                statement.push_str(prefix);
                statement.push(' ');
                let next = lines
                    .next()
                    .ok_or("Unfinished Spectre parameters statement.")?;
                original.push_str(next);
                fragment = next;
            } else {
                statement.push_str(body);
                break;
            }
        }
        let keys = assignments(&statement)?;
        let mut replacements = Vec::new();
        for (index, &(_, name, value_start)) in keys.iter().enumerate() {
            if let Some(value) = overrides.get(name) {
                let end = keys.get(index + 1).map_or(statement.len(), |key| key.0);
                let segment = &statement[value_start..end];
                let start = end - segment.trim_start().len();
                let end = value_start + segment.trim_end().len();
                if start >= end {
                    return Err(format!("Missing existing value for parameter {name:?}."));
                }
                patched.insert(name.to_owned());
                replacements.push((start..end, value));
            }
        }
        if replacements.is_empty() {
            output.push_str(&original);
            continue;
        }
        for (range, value) in replacements.into_iter().rev() {
            statement.replace_range(range, value.trim());
        }
        for comment in comments {
            output.push_str(&comment);
            output.push('\n');
        }
        output.push_str(&statement);
        output.push('\n');
    }

    let mut definitions = String::new();
    for (name, value) in overrides
        .iter()
        .filter(|(name, _)| !patched.contains(*name))
    {
        definitions.push_str(&format!("parameters {name}={}\n", value.trim()));
    }
    if !definitions.is_empty() {
        let (index, spectre) = insert_at.unwrap_or((output.len(), spectre));
        if !spectre {
            definitions.insert_str(0, "simulator lang=spectre\n");
            definitions.push_str("simulator lang=spice\n");
        }
        if index > 0 && !output[..index].ends_with('\n') {
            definitions.insert(0, '\n');
        }
        output.insert_str(index, &definitions);
    }
    Ok(output)
}

fn optional_file(root: &Path, path: &Path) -> Result<Option<PathBuf>> {
    match fs::symlink_metadata(path) {
        Ok(_) => project_file(root, path).map(Some),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn psf_file(root: &Path, dir: &Path, name: &str) -> Result<Option<PathBuf>> {
    match optional_file(root, &dir.join("psf").join(name))? {
        Some(file) => Ok(Some(file)),
        None => optional_file(root, &dir.join(name)),
    }
}

fn simulation_bias_file(root: &Path, run: &Path) -> Result<Option<PathBuf>> {
    for name in ["bias.dc", "dcOp.dc"] {
        if let Some(file) = psf_file(root, run, name)? {
            return Ok(Some(file));
        }
    }
    for directory in [run.join("psf"), run.to_path_buf()] {
        let folder = match directory.canonicalize() {
            Ok(path) if path.starts_with(root) && path.is_dir() => path,
            Ok(_) => return Err("Expected a PSF directory inside the project.".into()),
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(error.to_string()),
        };
        let mut candidates = Vec::new();
        for entry in fs::read_dir(folder).map_err(|error| error.to_string())? {
            let path = entry.map_err(|error| error.to_string())?.path();
            if path.extension().is_some_and(|extension| extension == "dc") {
                candidates.push(project_file(root, &path)?);
            }
        }
        match candidates.as_slice() {
            [] => {}
            [file] => return Ok(Some(file.clone())),
            _ => {
                return Err(
                    "Multiple DC analyses found. Name the operating-point analysis bias or dcOp."
                        .into(),
                )
            }
        }
    }
    Ok(None)
}

fn psf_values(text: &str) -> Result<impl Iterator<Item = &str>> {
    let mut lines = text.lines().map(str::trim);
    if !lines.any(|line| line == "VALUE") {
        return Err("Spectre ASCII PSF lacks its VALUE section.".into());
    }
    let mut in_properties = false;
    Ok(lines
        .take_while(|line| *line != "END")
        .filter_map(move |line| {
            if in_properties {
                in_properties = line != ")";
                return None;
            }
            if let Some((value, properties)) = line.split_once("PROP(") {
                in_properties = !properties.trim_end().ends_with(')');
                return Some(value.trim_end());
            }
            Some(line)
        }))
}

fn finite(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|value| value.is_finite())
}

#[derive(Default)]
struct Bias {
    volts: Voltages,
    idd_a: Option<f64>,
    scalars: BTreeMap<String, f64>,
}

fn parse_bias(text: &str) -> Result<Bias> {
    if text.lines().any(|line| line.trim() == "SWEEP") {
        return Err("Expected a single DC operating point, but the PSF contains a sweep.".into());
    }
    let mut bias = Bias::default();
    for row in psf_values(text)? {
        let mut words = row.split_whitespace();
        let Some(name) = words
            .next()
            .and_then(|word| word.strip_prefix('"'))
            .and_then(|word| word.strip_suffix('"'))
        else {
            continue;
        };
        let kind = words.next();
        let scalar = match kind {
            Some("\"V\"") | Some("\"I\"") | Some("\"A\"") | Some("\"Real\"") => {
                words.next().and_then(finite)
            }
            Some(value) => finite(value),
            None => None,
        };
        if kind == Some("\"V\"") {
            let value = scalar.ok_or_else(|| format!("Invalid DC PSF voltage for {name:?}."))?;
            bias.volts.insert(name.to_owned(), value);
        } else if name.eq_ignore_ascii_case("idd_a") || name.eq_ignore_ascii_case("vdd:p") {
            let current = scalar.ok_or_else(|| format!("Invalid DC PSF current for {name:?}."))?;
            bias.scalars.insert(name.to_owned(), current);
            if name.eq_ignore_ascii_case("idd_a") {
                bias.idd_a = Some(current);
            } else if bias.idd_a.is_none() {
                bias.idd_a = Some(-current);
            }
        } else if let Some(value) = scalar {
            if matches!(kind, Some("\"I\"" | "\"A\"" | "\"Real\"")) {
                bias.scalars.insert(name.to_owned(), value);
            } else {
                // Some ASCII exports omit the type tag for scalar node voltages.
                bias.volts.insert(name.to_owned(), value);
            }
        }
    }
    Ok(bias)
}

fn parse_ac(text: &str) -> Result<Map<String, Value>> {
    let mut points = Vec::new();
    let mut point: Option<AcPoint> = None;
    for row in psf_values(text)? {
        let Some((name, value)) = row.split_once(char::is_whitespace) else {
            continue;
        };
        let value = value.trim();
        if name == "\"freq\"" {
            if let Some(point) = point.take() {
                points.push(point.measure()?);
            }
            point = Some(AcPoint {
                hz: finite(value).ok_or("Invalid Spectre AC frequency.")?,
                ..AcPoint::default()
            });
            continue;
        }
        let signal = name.trim_matches('"').to_ascii_lowercase();
        if !["vinp", "vinn", "vout"].contains(&signal.as_str()) {
            continue;
        }
        let point = point.as_mut().ok_or("AC signal precedes its frequency.")?;
        let pair = value
            .strip_prefix('(')
            .and_then(|value| value.split_once(')'))
            .and_then(|(pair, _)| pair.split_once(char::is_whitespace));
        let Some((re, im)) = pair.and_then(|(re, im)| finite(re).zip(finite(im.trim()))) else {
            return Err(format!("Invalid complex AC value for {name}."));
        };
        match signal.as_str() {
            "vinp" => point.vinp = Some((re, im)),
            "vinn" => point.vinn = Some((re, im)),
            _ => point.vout = Some((re, im)),
        }
    }
    if let Some(point) = point {
        points.push(point.measure()?);
    }
    if points.is_empty() || points.windows(2).any(|p| p[0].hz >= p[1].hz) {
        return Err("Spectre AC sweep is empty or out of order.".into());
    }
    unwrap_phase(&mut points);
    let mut metrics = Map::from_iter([("low_freq_gain_db".into(), json!(points[0].gain_db))]);
    if let Some((hz, phase)) = crossing(&points, 0.0) {
        metrics.insert("ugf_hz".into(), json!(hz));
        metrics.insert("phase_margin_deg".into(), json!(180.0 + phase));
    }
    Ok(metrics)
}

fn direct_voltage(volts: &Voltages, net: &str) -> Option<f64> {
    volts
        .iter()
        .find_map(|(name, &value)| name.eq_ignore_ascii_case(net).then_some(value))
}

fn patch_device(text: &str, device: &str, field: &str, value: &str) -> Result<String> {
    if !valid_parameter_name(device) || !matches!(field, "w" | "l" | "lf") {
        return Err("Expected an instance and w, l or lf".into());
    }
    let mut out = String::new();
    let mut hits = 0;
    let mut count = 0;
    let mut active = false;
    for line in text.split_inclusive('\n') {
        if !active && line.split_whitespace().next() == Some(device) {
            active = true;
            count += 1;
        }
        if active {
            for part in line.split_inclusive(char::is_whitespace) {
                let token = part.trim_end();
                if let Some(old) = token.strip_prefix(&format!("{field}=")) {
                    if !old.parse::<f64>().is_ok_and(|x| x.is_finite() && x > 0.) {
                        return Err("Expected a positive SI literal in extracted device".into());
                    }
                    hits += 1;
                    out.push_str(&format!("{field}={value}{}", &part[token.len()..]));
                } else {
                    out.push_str(part);
                }
            }
            active = line.trim_end().ends_with('\\');
        } else {
            out.push_str(line);
        }
    }
    if count != 1 || hits != 1 || active {
        return Err(format!(
            "Ambiguous or absent extracted parameter {device}.{field}"
        ));
    }
    Ok(out)
}

pub(crate) fn sensitivity(
    ssh: Option<&str>,
    project: Option<&str>,
    mut args: SimArgs,
    pex: &str,
    bindings: &BTreeMap<String, String>,
) -> Result<Value> {
    let params = args
        .param_overrides
        .take()
        .ok_or("Missing trial parameters")?;
    validate_overrides(&params)?;
    args.pex_netlist_path = Some(pex.to_owned());
    let original = read(&input(&project_root(ssh, project)?, Path::new(pex))?)?;
    let first = original
        .lines()
        .find(|l| l.trim_start().starts_with("subckt "))
        .ok_or("Expected Spectre subckt")?
        .to_owned();
    run_spectre_sim_with(ssh, project, args, |dir, log, end, bin, argv| {
        let path = dir.join("include_1.net");
        let mut deck = read(&path)?;
        if !deck.lines().any(|line| line == first) {
            return Err("PEX must be first project-local include".into());
        }
        for (name, value) in params {
            let (device, field) = bindings
                .get(&name)
                .and_then(|v| v.split_once('.'))
                .ok_or("Missing instance.field binding")?;
            deck = patch_device(&deck, device, field, &value)?;
        }
        write(&path, &deck)?;
        execute(dir, log, end, bin, argv)
    })
}
#[test]
fn fixed_pex_targets_exact_device() {
    let s = "MP30 (a b c d) p w=1e-6\nMP3 (a b c d) p \\\n l=1e-6 w=4.6e-05\n";
    assert_eq!(
        patch_device(s, "MP3", "w", "40u").unwrap(),
        s.replace("4.6e-05", "40u")
    );
    assert!(patch_device(s, "MP", "w", "40u").is_err());
    assert!(patch_device(&s.repeat(2), "MP3", "w", "40u").is_err());
    assert!(patch_device(s, "MP3", "m", "2").is_err());
}

pub(crate) fn run_spectre_sim(
    ssh: Option<&str>,
    project: Option<&str>,
    args: SimArgs,
) -> Result<Value> {
    run_spectre_sim_with(ssh, project, args, execute)
}

fn run_spectre_sim_with(
    ssh: Option<&str>,
    project: Option<&str>,
    args: SimArgs,
    launch: impl FnOnce(&Path, &str, Instant, &str, &[&str]) -> Result<i32>,
) -> Result<Value> {
    let timeout = args.timeout_secs.unwrap_or(120);
    if !(1..=600).contains(&timeout) {
        return Err("timeout_secs must be between 1 and 600.".into());
    }
    let root = project_root(ssh, project)?;
    if Path::new(&args.netlist_path)
        .extension()
        .and_then(|ext| ext.to_str())
        != Some("scs")
    {
        return Err("netlist_path must name a Spectre .scs file.".into());
    }
    let source = input(&root, Path::new(&args.netlist_path))?;
    let pex = args
        .pex_netlist_path
        .as_deref()
        .map(|path| input(&root, Path::new(path)))
        .transpose()?;
    if pex.as_ref() == Some(&source) {
        return Err("pex_netlist_path must differ from the testbench path.".into());
    }
    let overrides = args.param_overrides.unwrap_or_default();
    validate_overrides(&overrides)?;
    let run = run_dir(&root, "spectre_sim")?;
    let staged = run.join("input.scs");
    stage_spectre_netlist(&root, &source, &staged, pex.as_deref())?;
    if !overrides.is_empty() {
        write(&staged, &patch_parameters(&read(&staged)?, &overrides)?)?;
    }
    let binary = if Path::new(SPECTRE).is_file() {
        SPECTRE
    } else {
        "spectre"
    };
    let status = launch(
        &run,
        "console.log",
        Instant::now() + Duration::from_secs(timeout),
        binary,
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
    );
    let mut result = simulation_result(
        &root,
        &run,
        args.mode.unwrap_or_default(),
        status,
        &args.dc_signals,
    );
    if let Some(path) = pex {
        result["pex_netlist_path"] = json!(relative(&root, &path));
    }
    Ok(result)
}

fn simulation_result(
    root: &Path,
    run: &Path,
    mode: Mode,
    status: Result<i32>,
    dc_signals: &BTreeSet<String>,
) -> Value {
    let counts = project_file(root, &run.join("spectre.log"))
        .and_then(|log| read(&log))
        .and_then(|text| simulation_counts(&text));
    let mut result = json!({
        "ok": false, "run_dir": relative(root, run),
        "errors": counts.as_ref().ok().map(|pair| pair.0),
        "warnings": counts.as_ref().ok().map(|pair| pair.1),
        "dc_nodes": {}, "metrics": {},
    });
    let measurement = (|| {
        let exit = status?;
        if exit != 0 {
            return Err(format!(
                "Spectre exited with status {exit}. Inspect spectre.log and console.log."
            ));
        }
        if counts?.0 != 0 {
            return Err("Spectre reported simulation errors.".into());
        }
        if mode == Mode::Raw {
            return Ok(());
        }
        if let Some(file) = simulation_bias_file(root, run)? {
            let bias = parse_bias(&read(&file)?)?;
            for signal in dc_signals {
                if let Some(value) = bias.volts.get(signal).or_else(|| bias.scalars.get(signal)) {
                    result["metrics"][format!("dc.{signal}")] = json!(value);
                }
            }
            for node in DC_NODES {
                if let Some((voltage, source)) = reported_voltage(&bias.volts, node) {
                    if !["vout", "vdd", "vss"].contains(&node) || source["method"] == "saved_node" {
                        result["dc_nodes"][node] = json!(voltage);
                    }
                }
            }
            if let Some(current) = bias.idd_a {
                result["dc_nodes"]["idd_a"] = json!(current);
                result["metrics"]["idd_a"] = json!(current);
            }
            if let Some(vout) = result["dc_nodes"]["vout"].as_f64() {
                result["metrics"]["vout_v"] = json!(vout);
            }
        }
        if mode == Mode::DcAcOpamp {
            if let Some(file) = psf_file(root, run, "openloop.ac")? {
                let ac = parse_ac(&read(&file)?)?;
                result["metrics"].as_object_mut().unwrap().extend(ac);
            }
        }
        Ok(())
    })();
    match measurement {
        Ok(()) => result["ok"] = json!(true),
        Err(error) => result["error"] = json!(error),
    }
    result
}

fn project_dir(root: &Path, input: &str) -> Result<PathBuf> {
    let path = Path::new(input);
    if input.is_empty()
        || path.is_absolute()
        || path.components().any(|part| part == Component::ParentDir)
    {
        return Err(format!("Expected a relative project directory: {input:?}."));
    }
    let path = root.join(path);
    let directory =
        fs::canonicalize(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    if !directory.starts_with(root) || !directory.is_dir() {
        return Err(format!(
            "Expected a directory within the project: {input:?}."
        ));
    }
    Ok(directory)
}

fn pex_statements(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut continues = false;
    for line in text
        .lines()
        .map(|line| line_comment(line.trim()).0.trim_end())
    {
        if line.is_empty() || line.starts_with('*') {
            continue;
        }
        let (fragment, next_continues) = line
            .strip_suffix('\\')
            .map_or((line, false), |line| (line, true));
        let spice_continuation = fragment.strip_prefix('+');
        if let Some(previous) = lines
            .last_mut()
            .filter(|_| continues || spice_continuation.is_some())
        {
            previous.push(' ');
            previous.push_str(spice_continuation.unwrap_or(fragment));
        } else {
            lines.push(fragment.to_owned());
        }
        continues = next_continues;
    }
    lines
}

fn calibre_net(model: &str) -> Option<String> {
    let (prefix, net) = model.trim_matches('"').rsplit_once('%')?;
    (prefix.get(..3)?.eq_ignore_ascii_case("pm_") && !net.is_empty())
        .then(|| net.to_ascii_lowercase())
}

fn clean_node(node: &str) -> String {
    node.trim_matches('"')
        .replace('\\', "")
        .to_ascii_lowercase()
}

fn pex_value(value: &str) -> Option<f64> {
    let value = value.trim_matches('"');
    let end = value
        .trim_end_matches(|ch: char| ch.is_ascii_alphabetic())
        .len();
    let number = finite(&value[..end])?;
    let suffix = &value[end..];
    let scale = if suffix == "M" {
        1e6
    } else {
        match suffix.to_ascii_lowercase().as_str() {
            "" => 1.0,
            "a" => 1e-18,
            "f" => 1e-15,
            "p" => 1e-12,
            "n" => 1e-9,
            "u" => 1e-6,
            "m" => 1e-3,
            "k" => 1e3,
            "meg" => 1e6,
            "g" => 1e9,
            "t" => 1e12,
            _ => return None,
        }
    };
    Some(number * scale)
}

fn endpoint_net(
    node: &str,
    known: &BTreeSet<String>,
    aliases: &BTreeMap<String, String>,
) -> Option<String> {
    let node = clean_node(node);
    if let Some(net) = aliases.get(&node) {
        return Some(net.clone());
    }
    if let Some((net, _)) = node.rsplit_once(':') {
        if !net.is_empty() {
            return Some(net.to_owned());
        }
    }
    if let Some(suffix) = node.strip_prefix("n_") {
        // Calibre names can contain underscores. Prefer the longest declared prefix.
        if let Some(net) = suffix
            .rmatch_indices('_')
            .find_map(|(index, _)| known.get(&suffix[..index]))
        {
            return Some(net.clone());
        }
        return None;
    }
    (!node.is_empty()).then_some(node)
}

#[derive(Default, Serialize)]
struct NetParasitics {
    net: String,
    resistor_count: usize,
    capacitor_count: usize,
    total_capacitance_ff: f64,
}

fn extract_parasitics(files: &[Vec<String>]) -> Result<Vec<NetParasitics>> {
    let mut known = BTreeSet::new();
    let mut aliases = BTreeMap::new();
    for statement in files.iter().flatten() {
        let mut words = statement.split_whitespace();
        let keyword = words.next().unwrap_or_default().to_ascii_lowercase();
        if matches!(keyword.as_str(), "subckt" | ".subckt") {
            if let Some(model) = words.next() {
                if let Some(net) = calibre_net(model) {
                    known.insert(net);
                } else {
                    let ports = words.take_while(|word| !word.contains('='));
                    known.extend(
                        ports
                            .map(|word| clean_node(word.trim_matches(['(', ')'])))
                            .filter(|word| !word.is_empty()),
                    );
                }
            }
        } else if keyword.starts_with('x') {
            let mut tokens = statement
                .split(|ch: char| ch.is_whitespace() || matches!(ch, '(' | ')'))
                .filter(|token| !token.is_empty())
                .skip(1);
            let terminals: Vec<_> = tokens
                .by_ref()
                .take_while(|word| !word.contains('='))
                .collect();
            if let Some((model, nodes)) = terminals.split_last() {
                if let Some(net) = calibre_net(model) {
                    known.insert(net.clone());
                    for node in nodes {
                        let node = clean_node(node);
                        // Shared bulk/ground terminals do not belong to each RC subcircuit.
                        if node.starts_with("n_") {
                            aliases.insert(node, net.clone());
                        }
                    }
                }
            }
        }
    }

    let mut nets = BTreeMap::<String, NetParasitics>::new();
    for file in files {
        let mut owner = None;
        for statement in file {
            let mut words = statement.split_whitespace();
            let instance = words.next().unwrap_or_default();
            match instance.to_ascii_lowercase().as_str() {
                "subckt" | ".subckt" => {
                    owner = words.next().and_then(calibre_net);
                    continue;
                }
                "ends" | ".ends" => {
                    owner = None;
                    continue;
                }
                _ => {}
            }
            let (nodes, kind, value) = if let Some((_, nodes)) = statement.split_once('(') {
                let Some((nodes, tail)) = nodes.split_once(')') else {
                    continue;
                };
                let mut tail = tail.split_whitespace();
                let kind = match tail.next() {
                    Some(word) if word.eq_ignore_ascii_case("resistor") => 'r',
                    Some(word) if word.eq_ignore_ascii_case("capacitor") => 'c',
                    _ => continue,
                };
                let value = if kind == 'c' {
                    let parameters = tail.collect::<Vec<_>>().join(" ");
                    assignments(&parameters)?
                        .into_iter()
                        .find_map(|(_, key, start)| {
                            key.eq_ignore_ascii_case("c")
                                .then(|| {
                                    parameters[start..]
                                        .split_whitespace()
                                        .next()
                                        .and_then(pex_value)
                                })
                                .flatten()
                        })
                } else {
                    None
                };
                (nodes.split_whitespace().collect::<Vec<_>>(), kind, value)
            } else {
                let Some(kind @ ('c' | 'r')) =
                    instance.chars().next().map(|ch| ch.to_ascii_lowercase())
                else {
                    continue;
                };
                let nodes: Vec<_> = words.by_ref().take(2).collect();
                (nodes, kind, words.next().and_then(pex_value))
            };
            if nodes.len() != 2 {
                continue;
            }
            let capacitance_ff = if kind == 'c' {
                value
                    .map(|farad| farad * 1e15)
                    .filter(|value| value.is_finite() && *value >= 0.0)
                    .ok_or_else(|| format!("Cannot read extracted capacitance for {instance:?}."))?
            } else {
                0.0
            };
            let incident = if let Some(net) = &owner {
                // Node numbers are local to the xRC RC subcircuit. Count its
                // ground-referenced shunts here and explicit coupling at each endpoint.
                BTreeSet::from([net.clone()])
            } else {
                nodes
                    .into_iter()
                    .filter_map(|node| endpoint_net(node, &known, &aliases))
                    .collect()
            };
            for net in incident {
                let stats = nets.entry(net.clone()).or_insert_with(|| NetParasitics {
                    net,
                    ..NetParasitics::default()
                });
                if kind == 'r' {
                    stats.resistor_count += 1;
                } else {
                    stats.capacitor_count += 1;
                    stats.total_capacitance_ff += capacitance_ff;
                }
            }
        }
    }
    let mut nets: Vec<_> = nets.into_values().collect();
    nets.sort_by(|a, b| {
        b.total_capacitance_ff
            .total_cmp(&a.total_capacitance_ff)
            .then_with(|| b.resistor_count.cmp(&a.resistor_count))
            .then_with(|| a.net.cmp(&b.net))
    });
    Ok(nets)
}

fn read_pex(root: &Path, dir: &Path) -> Result<Vec<NetParasitics>> {
    let mut files = BTreeSet::new();
    for entry in fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))? {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                let name = name.to_ascii_lowercase();
                [".dist", ".pex.scs", ".pex", ".pxi"]
                    .iter()
                    .any(|ext| name.ends_with(ext))
            })
        {
            files.insert(project_file(root, &path)?);
        }
    }
    if files.is_empty() {
        return Err("No Calibre .dist, .pex.scs, .pex or .pxi files found in pex_dir.".into());
    }
    let inputs = files
        .iter()
        .map(|file| read(file).map(|text| pex_statements(&text)))
        .collect::<Result<Vec<_>>>()?;
    let parasitics = extract_parasitics(&inputs)?;
    if parasitics.is_empty() {
        return Err("No extracted resistors or capacitors found in pex_dir.".into());
    }
    Ok(parasitics)
}

fn split_scope(name: &str) -> (&str, &str) {
    name.rsplit_once('.').unwrap_or(("", name))
}

fn subnodes<'a>(volts: &'a Voltages, net: &str) -> Vec<(&'a str, f64)> {
    let prefixes = [format!("n_{net}_"), format!("{net}:"), format!("{net}#")];
    volts
        .iter()
        .filter_map(|(name, &value)| {
            let local = split_scope(name).1.to_ascii_lowercase();
            prefixes
                .iter()
                .any(|prefix| local.starts_with(prefix))
                .then_some((name.as_str(), value))
        })
        .collect()
}

fn reported_voltage(volts: &Voltages, net: &str) -> Option<(f64, Value)> {
    let mut exact = volts
        .iter()
        .filter(|(name, _)| split_scope(name).1.eq_ignore_ascii_case(net));
    if let Some((name, &value)) = exact
        .clone()
        .find(|(name, _)| name.eq_ignore_ascii_case(net))
    {
        return Some((value, json!({"method": "saved_node", "node": name})));
    }
    if let Some((name, &value)) = exact.next().filter(|_| exact.next().is_none()) {
        return Some((value, json!({"method": "saved_node", "node": name})));
    }
    let nodes = subnodes(volts, net);
    let scopes: BTreeSet<_> = nodes.iter().map(|(name, _)| split_scope(name).0).collect();
    if scopes.len() != 1 {
        return None;
    }
    let mut values: Vec<_> = nodes.iter().map(|(_, value)| *value).collect();
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    let value = (values[(values.len() - 1) / 2] + values[middle]) / 2.0;
    Some((
        value,
        json!({"method": "median_of_saved_subnodes", "sample_count": values.len()}),
    ))
}

fn ir_drops(volts: &Voltages, vdd: f64) -> Vec<Value> {
    let mut drops = Vec::new();
    for (net, supply) in [("vdd", Some(vdd)), ("vss", Some(0.0)), ("mirror", None)] {
        let nodes = subnodes(volts, net);
        let mut scopes = BTreeMap::<&str, Vec<(&str, f64)>>::new();
        for node in nodes {
            scopes.entry(split_scope(node.0).0).or_default().push(node);
        }
        for (scope, nodes) in scopes {
            let local_reference = if scope.is_empty() {
                net.to_owned()
            } else {
                format!("{scope}.{net}")
            };
            let reference = direct_voltage(volts, &local_reference)
                .map(|value| (local_reference.as_str(), value))
                .or_else(|| {
                    if let Some(nominal) = supply {
                        direct_voltage(volts, net)
                            .map(|value| (net, value))
                            .or(Some(("nominal", nominal)))
                    } else if nodes.len() >= 2 {
                        nodes.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1))
                    } else {
                        None
                    }
                });
            let Some((reference_node, reference_v)) = reference else {
                continue;
            };
            let delta = |value: f64| match net {
                "vdd" => reference_v - value,
                "vss" => value - reference_v,
                _ => (value - reference_v).abs(),
            };
            let (worst, voltage) = nodes
                .iter()
                .copied()
                .max_by(|a, b| delta(a.1).total_cmp(&delta(b.1)))
                .expect("each scope contains a saved subnode");
            let drop_v = delta(voltage).max(0.0);
            drops.push(json!({
                "net": net, "reference_node": reference_node, "reference_v": reference_v,
                "worst_node": worst, "worst_node_v": voltage, "drop_v": drop_v,
                "sample_count": nodes.len(), "flagged": drop_v >= 0.01 * vdd,
            }));
        }
    }
    drops
}

fn operating_point(bias: &Bias, range: [f64; 2], vdd: f64) -> Value {
    let mut findings = Vec::new();
    let mut recommendations = Vec::new();
    let mut sources = BTreeMap::new();
    let mut nodes = BTreeMap::new();
    for net in ["vout", "out1", "mirror", "vdd", "vss"] {
        if let Some((voltage, source)) = reported_voltage(&bias.volts, net) {
            // A subnode median is useful for internal nodes but does not establish
            // the actual output port voltage or supply reference.
            if ["vout", "vdd", "vss"].contains(&net) && source["method"] != "saved_node" {
                continue;
            }
            sources.insert(net, source);
            nodes.insert(net, voltage);
        }
    }
    let status = match nodes.get("vout").copied() {
        Some(vout) if vout < range[0] || vout > range[1] => {
            findings.push(json!({
                "code": "vout_rail_drift", "vout_v": vout, "target_vout_range": range,
                "toward_rail": if vout < range[0] { "vss" } else { "vdd" },
            }));
            recommendations.push("Compare pre- and post-layout output-stage DC currents and device operating regions. Check output and supply route resistance and re-extract after any routing changes.");
            "drift"
        }
        Some(_) => "nominal",
        None => {
            findings.push(json!({"code": "missing_vout"}));
            recommendations.push("Save the top-level vout voltage in the Spectre bias analysis and rerun the diagnosis.");
            "unknown"
        }
    };
    let drops = ir_drops(&bias.volts, vdd);
    for drop in drops.iter().filter(|drop| drop["flagged"] == true) {
        findings.push(json!({"code": "ir_drop", "measurement": drop}));
    }
    if drops.iter().any(|drop| drop["flagged"] == true) {
        recommendations.push("Cross-probe the reported terminals in the extracted layout. Check narrow routes and via arrays, then reduce series resistance and re-extract.");
    }
    let status = if status == "nominal" && !findings.is_empty() {
        "ir_drop"
    } else {
        status
    };
    json!({
        "operating_point": status, "dc_nodes": nodes, "dc_node_sources": sources,
        "target_vout_range": range, "ir_drop_threshold_v": 0.01 * vdd,
        "ir_drops": drops, "findings": findings, "recommendations": recommendations,
    })
}

fn drc_count(text: &str, cell: &str) -> Result<u64> {
    let field = |key: &str| {
        text.lines()
            .filter_map(|l| l.trim().strip_prefix(key).map(str::trim))
            .collect::<Vec<_>>()
    };
    if field("Layout Primary Cell:") != [cell] || cell.is_empty() {
        return Err("Missing or mismatched DRC cell".into());
    }
    let counts = field("TOTAL DRC Results Generated:");
    let [line] = counts.as_slice() else {
        return Err("Missing or ambiguous DRC total".into());
    };
    line.split_whitespace()
        .next()
        .and_then(|x| x.parse().ok())
        .ok_or("Invalid DRC total".into())
}

fn next_steps(
    checks: &Value,
    pre: Option<f64>,
    post: Option<f64>,
    range: [f64; 2],
    limit: Option<f64>,
    drc: Option<u64>,
    errors: u64,
) -> Value {
    let mut actions = Vec::new();
    let delta = post.zip(pre).map(|(p, b)| p - b);
    if errors != 0 || post.is_none() {
        actions.push("repair_simulation");
    }
    if pre.is_none() {
        actions.push("obtain_pre_bias");
    }
    if pre.is_some_and(|v| v < range[0] || v > range[1]) {
        actions.push("check_pre_bias");
    }
    if delta.zip(limit).is_some_and(|(d, l)| d.abs() > l) {
        actions.push("isolate_bias_shift");
    }
    for (key, action) in [
        ("vout_v", "sweep_output_stage_bias"),
        ("low_freq_gain_db", "check_operating_regions"),
        ("ugf_hz", "sweep_compensation_and_recheck_phase_margin"),
        ("phase_margin_deg", "check_stability"),
        ("idd_a", "review_current_budget"),
    ] {
        if let Some(c) = checks.get(key) {
            if c["status"] == "fail" {
                actions.push(action);
            } else if c["status"] != "pass" && !actions.contains(&"obtain_missing_measurements") {
                actions.push("obtain_missing_measurements");
            }
        }
    }
    match drc {
        None => actions.push("obtain_drc"),
        Some(0) => (),
        Some(_) => actions.push("repair_drc"),
    }
    json!({"pre_vout_v":pre,"post_minus_pre_v":delta,"max_bias_shift_v":limit,"drc_results":drc,"next_actions":actions,"review_required":!actions.is_empty(),"scope":"Triage only. Verify matching testbenches, LVS, warnings and corners separately."})
}

#[test]
fn candidate_drc_requires_matching_cell_and_total() {
    let s = "Layout Primary Cell: r6b\nTOTAL DRC Results Generated: 91 (91)";
    assert_eq!(drc_count(s, "r6b").unwrap(), 91);
    assert!(drc_count(s, "r5").is_err());
    assert!(drc_count("Layout Primary Cell: r6b", "r6b").is_err());
}
#[test]
fn candidate_distinguishes_post_pass_from_review() {
    let r = next_steps(
        &json!({"vout_v":{"status":"pass"}}),
        Some(0.139),
        Some(0.623),
        [0.45, 0.75],
        Some(0.1),
        Some(91),
        0,
    );
    assert_eq!(
        r["next_actions"],
        json!(["check_pre_bias", "isolate_bias_shift", "repair_drc"])
    );
    assert_eq!(r["review_required"], true);
}
#[test]
fn candidate_prioritizes_bias_over_bandwidth() {
    let r = next_steps(
        &json!({"vout_v":{"status":"fail"},"ugf_hz":{"status":"fail"}}),
        Some(0.535),
        Some(0.998),
        [0.45, 0.75],
        None,
        None,
        0,
    );
    assert_eq!(r["next_actions"][0], "sweep_output_stage_bias");
    assert_eq!(r["next_actions"][2], "obtain_drc");
}

pub(crate) fn diagnose_postlayout(
    ssh: Option<&str>,
    project: Option<&str>,
    args: DiagnosisArgs,
) -> Result<Value> {
    let range = args.target_vout_range.unwrap_or([0.45, 0.75]);
    let vdd = args.vdd_v.unwrap_or(1.2);
    if !vdd.is_finite() || vdd <= 0.0 {
        return Err("vdd_v must be finite and positive.".into());
    }
    if !range.iter().all(|bound| bound.is_finite()) || range[0] > range[1] {
        return Err("target_vout_range must be a pair of finite, ordered voltages.".into());
    }
    let targets = [
        ("low_freq_gain_db", args.min_gain_db, None),
        ("ugf_hz", args.min_ugf_hz, None),
        ("phase_margin_deg", args.min_pm_deg, None),
        ("idd_a", None, args.max_idd_a),
        ("vout_v", Some(range[0]), Some(range[1])),
    ];
    let root = project_root(ssh, project)?;
    let pex_dir = project_dir(&root, &args.pex_dir)?;
    let post_dir = project_dir(&root, &args.post_dir)?;
    let parasitics = read_pex(&root, &pex_dir)?;
    let log = project_file(&root, &post_dir.join("spectre.log"))?;
    let (errors, warnings) = simulation_counts(&read(&log)?)?;
    let dc = psf_file(&root, &post_dir, "bias.dc")?.ok_or("Missing Spectre psf/bias.dc.")?;
    let bias = parse_bias(&read(&dc)?)?;
    let mut report = operating_point(&bias, range, vdd);
    report["ok"] = json!(errors == 0);
    report["pex_dir"] = json!(relative(&root, &pex_dir));
    report["post_dir"] = json!(relative(&root, &post_dir));
    report["errors"] = json!(errors);
    report["warnings"] = json!(warnings);
    let mut metrics = Map::new();
    if errors == 0 {
        if let Some(vout) = report["dc_nodes"]["vout"].as_f64() {
            metrics.insert("vout_v".into(), json!(vout));
        }
        if let Some(idd) = bias.idd_a {
            metrics.insert("idd_a".into(), json!(idd));
        }
        if let Some(ac) = psf_file(&root, &post_dir, "openloop.ac")? {
            match parse_ac(&read(&ac)?) {
                Ok(ac) => metrics.extend(ac),
                Err(error) => report["ac_error"] = json!(error),
            }
        }
    }
    let checks: Map<String, Value> = targets
        .into_iter()
        .filter(|(_, min, max)| min.is_some() || max.is_some())
        .map(|(name, min, max)| {
            let measured = metrics.get(name).and_then(Value::as_f64);
            let shortfall = measured.map(|value| {
                let below = min.map_or(0.0, |bound| bound - value);
                let above = max.map_or(0.0, |bound| value - bound);
                below.max(above).max(0.0)
            });
            let status = match shortfall {
                Some(0.0) => "pass",
                Some(_) => "fail",
                None => "missing",
            };
            (
                name.to_owned(),
                json!({"measured": measured, "min": min, "max": max,
                       "shortfall": shortfall, "status": status}),
            )
        })
        .collect();
    report["targets_met"] = json!(errors == 0 && checks.values().all(|c| c["status"] == "pass"));
    report["target_checks"] = json!(checks);
    if args
        .max_bias_shift_v
        .is_some_and(|v| !v.is_finite() || v < 0.0)
    {
        return Err("Invalid bias shift limit".into());
    }
    let pre = if let Some(name) = &args.pre_dir {
        let dir = project_dir(&root, name)?;
        if dir == post_dir {
            return Err("Pre and post directories must differ".into());
        }
        let (e, w) = simulation_counts(&read(&project_file(&root, &dir.join("spectre.log"))?)?)?;
        if e != 0 {
            return Err("Pre-layout Spectre errors".into());
        }
        report["pre_warnings"] = json!(w);
        let dc = psf_file(&root, &dir, "bias.dc")?.ok_or("Missing pre bias")?;
        let bias = parse_bias(&read(&dc)?)?;
        bias.volts.get("vout").copied()
    } else {
        None
    };
    let drc = match (&args.drc_summary, &args.layout_cell) {
        (Some(file), Some(cell)) => {
            if !cell.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                || project_file(&root, &pex_dir.join(format!("{cell}.pex.scs"))).is_err()
            {
                return Err("Expected matching Calibre cell.pex.scs".into());
            }
            Some(drc_count(&read(&input(&root, Path::new(file))?)?, cell)?)
        }
        (None, None) => None,
        _ => return Err("Supply both drc_summary and layout_cell".into()),
    };
    report["candidate_review"] = next_steps(
        &report["target_checks"],
        pre,
        metrics.get("vout_v").and_then(Value::as_f64),
        range,
        args.max_bias_shift_v,
        drc,
        errors,
    );
    report["candidate_review"]["pre_dir"] = json!(args.pre_dir);
    report["candidate_review"]["drc_summary"] = json!(args.drc_summary);
    report["metrics"] = json!(metrics);
    report["top_parasitic_nets"] = json!(parasitics.iter().take(10).collect::<Vec<_>>());
    report["parasitic_nets"] = json!(parasitics);
    if errors != 0 {
        report["operating_point"] = json!("unknown");
        report["findings"]
            .as_array_mut()
            .unwrap()
            .push(json!({"code": "spectre_errors", "count": errors}));
        report["recommendations"].as_array_mut().unwrap().push(json!("Resolve Spectre errors in the post-layout log and rerun before using the bias results."));
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            let name = format!(
                "ic-agent-spectre-test-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            );
            let path = std::env::temp_dir().join(name);
            fs::create_dir(&path).unwrap();
            Self(path.canonicalize().unwrap())
        }

        fn write(&self, path: &str, text: &str) {
            let path = self.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            write(&path, text).unwrap();
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn confines_decks_dependencies_pex_files_and_psf_paths() {
        let root = Fixture::new();
        let outside = Fixture::new();
        outside.write("external.scs", "simulator lang=spectre\n");
        outside.write("run/bias.dc", "VALUE\nEND\n");
        outside.write("run/external.pex", "r1 vout vss 1\n");
        symlink(outside.0.join("external.scs"), root.0.join("deck.scs")).unwrap();
        symlink(outside.0.join("run"), root.0.join("post")).unwrap();
        for path in [
            "../deck.scs",
            root.0.join("deck.scs").to_str().unwrap(),
            "deck.scs",
        ] {
            let args = serde_json::from_value(json!({"netlist_path": path})).unwrap();
            assert!(run_spectre_sim(None, root.0.to_str(), args)
                .unwrap_err()
                .contains("within the project"));
        }
        assert!(project_dir(&root.0, "post").is_err());
        assert!(project_dir(&root.0, "../post").is_err());
        assert!(project_dir(&root.0, root.0.to_str().unwrap()).is_err());

        root.write("top.scs", "include \"deck.scs\"\n");
        let args = serde_json::from_value(json!({"netlist_path": "top.scs"})).unwrap();
        assert!(run_spectre_sim(None, root.0.to_str(), args)
            .unwrap_err()
            .contains("within the project"));

        root.write(
            "known/run/spectre.log",
            "spectre completes with 0 errors, 0 warnings.\n",
        );
        let run = root.0.join("known/run");
        symlink(outside.0.join("run"), run.join("psf")).unwrap();
        symlink(outside.0.join("run/external.pex"), run.join("bad.pex")).unwrap();
        assert!(psf_file(&root.0, &run, "bias.dc").is_err());
        assert!(read_pex(&root.0, &run).is_err());
    }

    #[test]
    fn binds_pex_include_and_preserves_relative_dependencies() {
        let root = Fixture::new();
        let template = "simulator lang=spice\n.include \"__IC_AGENT_PEX__\"\n";
        root.write("bench/input.scs", template);
        root.write("pex/device.dist", ".include \"device.dist.pex\"\n");
        root.write("pex/device.dist.pex", "r1 a b 1\n");
        let args = || {
            serde_json::from_value(json!({
                "netlist_path": "bench/input.scs",
                "pex_netlist_path": "pex/device.dist",
                "mode": "raw",
            }))
            .unwrap()
        };
        let result = run_spectre_sim_with(None, root.0.to_str(), args(), |run, _, _, _, _| {
            assert_eq!(
                read(&run.join("input.scs")).unwrap(),
                "simulator lang=spice\n.include \"include_1.net\"\n"
            );
            assert_eq!(
                read(&run.join("include_1.net")).unwrap(),
                ".include \"include_2.net\"\n"
            );
            assert_eq!(read(&run.join("include_2.net")).unwrap(), "r1 a b 1\n");
            write(
                &run.join("spectre.log"),
                "spectre completes with 0 errors, 0 warnings.\n",
            )?;
            Ok(0)
        })
        .unwrap();
        assert_eq!(result["ok"], true);
        assert_eq!(result["pex_netlist_path"], "pex/device.dist");
        assert_eq!(read(&root.0.join("bench/input.scs")).unwrap(), template);

        root.write("bench/input.scs", "simulator lang=spectre\n");
        assert!(run_spectre_sim(None, root.0.to_str(), args())
            .unwrap_err()
            .contains("__IC_AGENT_PEX__"));
        root.write("bench/input.scs", &template.repeat(2));
        assert!(run_spectre_sim(None, root.0.to_str(), args())
            .unwrap_err()
            .contains("Use one"));
    }

    #[test]
    fn diagnosis_reports_target_shortfalls_and_missing_measurements() {
        let root = Fixture::new();
        root.write(
            "pex/device.dist",
            ".subckt dut vout vss\nc1 vout vss 1f\n.ends\n",
        );
        root.write(
            "post/spectre.log",
            "spectre completes with 0 errors, 0 warnings.\n",
        );
        root.write(
            "post/psf/bias.dc",
            "VALUE\n\"vout\" \"V\" 0.7\n\"VDD:p\" \"I\" -0.00013\nEND\n",
        );
        root.write(
            "post/psf/openloop.ac",
            concat!(
                "VALUE\n\"freq\" 1\n\"vinp\" (0.5 0)\n\"vinn\" (-0.5 0)\n\"vout\" (10 0)\n",
                "\"freq\" 1e6\n\"vinp\" (0.5 0)\n\"vinn\" (-0.5 0)\n\"vout\" (2 0)\nEND\n",
            ),
        );
        let args = serde_json::from_value(json!({
            "pex_dir": "pex", "post_dir": "post", "min_gain_db": 40, "min_ugf_hz": 40e6,
            "min_pm_deg": 75, "max_idd_a": 120e-6, "target_vout_range": [0.5, 0.85],
        }))
        .unwrap();
        let report = diagnose_postlayout(None, root.0.to_str(), args).unwrap();
        let checks = &report["target_checks"];
        assert_eq!(report["targets_met"], false);
        assert_eq!(checks["low_freq_gain_db"]["shortfall"], 20.0);
        assert_eq!(checks["ugf_hz"]["status"], "missing");
        assert_eq!(checks["phase_margin_deg"]["status"], "missing");
        assert!((checks["idd_a"]["shortfall"].as_f64().unwrap() - 10e-6).abs() < 1e-12);
        assert_eq!(checks["vout_v"]["status"], "pass");
    }

    #[test]
    fn stages_dependencies_and_patches_only_global_parameters() {
        let root = Fixture::new();
        let source = "// testbench\nsimulator lang=spectre\ninclude \"lib/dev.scs\"\n\
            parameters w=1u l = ( base + 2n ) \\\n  m=2 // keep this\n\
            subckt dut ( a b )\nparameters w=5u\nends dut\n";
        root.write("circuit.scs", source);
        root.write("lib/dev.scs", "include \"../models.scs\"\n");
        root.write("models.scs", "parameters base=1u\n");
        let run = run_dir(&root.0, "spectre_sim").unwrap();
        let dest = run.join("input.scs");
        stage_spectre_netlist(&root.0, &root.0.join("circuit.scs"), &dest, None).unwrap();
        let overrides = BTreeMap::from([
            ("w".into(), "2u".into()),
            ("l".into(), "(4 * nlen)".into()),
            ("nlen".into(), "10n".into()),
        ]);
        validate_overrides(&overrides).unwrap();
        let patched = patch_parameters(&read(&dest).unwrap(), &overrides).unwrap();
        write(&dest, &patched).unwrap();
        assert!(patched
            .contains("simulator lang=spectre\nparameters nlen=10n\ninclude \"include_1.net\""));
        assert!(patched.contains("// keep this\nparameters w=2u l = (4 * nlen)"));
        assert!(patched.contains("m=2\n"));
        assert!(patched.contains("parameters w=5u\n"));
        assert_eq!(read(&root.0.join("circuit.scs")).unwrap(), source);
        assert_eq!(
            read(&run.join("include_1.net")).unwrap(),
            "include \"include_2.net\"\n"
        );
        assert_eq!(
            read(&run.join("include_2.net")).unwrap(),
            "parameters base=1u\n"
        );
        assert_ne!(run, run_dir(&root.0, "spectre_sim").unwrap());
    }

    #[test]
    fn validates_parameter_values_and_inserts_into_a_parameterless_deck() {
        for value in [
            "",
            "1u\nsave *",
            "1u // comment",
            "1u other=2u",
            "(1u",
            "1u; other=2u",
        ] {
            assert!(
                validate_overrides(&BTreeMap::from([("w".into(), value.into())])).is_err(),
                "{value:?}"
            );
        }
        assert!(validate_overrides(&BTreeMap::from([("0invalid".into(), "1u".into())])).is_err());
        let overrides = BTreeMap::from([("vdd_nom".into(), "condition == 1 ? 1.2 : 0.9".into())]);
        validate_overrides(&overrides).unwrap();
        assert_eq!(
            patch_parameters("simulator lang=spectre\nbias dc\n", &overrides).unwrap(),
            "simulator lang=spectre\nparameters vdd_nom=condition == 1 ? 1.2 : 0.9\nbias dc\n"
        );
    }

    #[test]
    fn ranks_calibre_nets_and_counts_each_coupling_at_both_ends() {
        let inputs = [
            r"subckt TOP ( 0 out out_stage )
x_pm_top\%out_stage ( N_out_stage_t0 \
 N_out_stage_t1 0 ) PM_TOP\%out_stage
x_pm_top\%out ( N_out_a 0 ) PM_TOP\%out
ends",
            r"subckt PM_TOP\%out_stage ( 1 2 0 )
rLocal ( 1 2 ) resistor r=10
cShunt ( 1 0 ) capacitor c = 2f
ends
.subckt PM_TOP%out 1 0
r1 1 2 14
c2 2 0
+ 2.5e-15
.ends",
            "cc1 ( N_out_a N_out_stage_t1 ) capacitor c=3f\n\
             cc2 ( N_out_stage_t0 N_out_stage_t1 ) capacitor c=1f",
        ]
        .map(pex_statements);
        let nets = json!(extract_parasitics(&inputs).unwrap());
        assert_eq!(nets.as_array().unwrap().len(), 2);
        assert_eq!(nets[0]["net"], "out_stage");
        assert_eq!(nets[0]["resistor_count"], 1);
        assert_eq!(nets[0]["capacitor_count"], 3);
        assert!((nets[0]["total_capacitance_ff"].as_f64().unwrap() - 6.0).abs() < 1e-12);
        assert_eq!(nets[1]["net"], "out");
        assert_eq!(nets[1]["resistor_count"], 1);
        assert_eq!(nets[1]["capacitor_count"], 2);
        assert!((nets[1]["total_capacitance_ff"].as_f64().unwrap() - 5.5).abs() < 1e-12);
    }

    #[test]
    fn interpolates_ascii_psf_ac_in_log_frequency_and_unwraps_phase() {
        let ac = parse_ac(
            r#"HEADER
VALUE
"freq" 1e2
"vinp" (0.5 0)
"vinn" (-0.5 0)
"vout" (-9.84807753012208 -1.7364817766693)
"freq" 1e6
"vinp" (0.5 0)
"vinn" (-0.5 0)
"vout" (-0.0984807753012208 0.017364817766693)
END"#,
        )
        .unwrap();
        assert!((ac["low_freq_gain_db"].as_f64().unwrap() - 20.0).abs() < 1e-9);
        assert!((ac["ugf_hz"].as_f64().unwrap() - 1e4).abs() < 1e-9);
        assert!(ac["phase_margin_deg"].as_f64().unwrap().abs() < 1e-9);
    }

    #[test]
    fn optimizer_can_request_arbitrary_saved_dc_signals() {
        let fixture = Fixture::new();
        let source = "simulator lang=spectre\nparameters r_div=2k\ndivider dc\n";
        fixture.write("divider.scs", source);
        let args = SimArgs {
            netlist_path: "divider.scs".into(),
            pex_netlist_path: None,
            param_overrides: Some(BTreeMap::from([("r_div".into(), "4k".into())])),
            mode: Some(Mode::DcOnly),
            timeout_secs: Some(4),
            dc_signals: BTreeSet::from(["divider.tap".into(), "VSENSE:p".into(), "scalar".into()]),
        };
        let result =
            run_spectre_sim_with(None, fixture.0.to_str(), args, |run, _, _, _, arguments| {
                assert!(arguments.contains(&"input.scs"));
                assert!(read(&run.join("input.scs"))
                    .unwrap()
                    .contains("parameters r_div=4k"));
                let status = std::process::Command::new("/bin/sh")
                    .arg("-c")
                    .arg(
                        r#"set -e
/bin/mkdir psf
printf '%s\n' 'spectre completes with 0 errors, 0 warnings.' > spectre.log
/bin/cat > psf/divider.dc <<'PSF'
VALUE
"divider.tap" "V" 0.6
"VSENSE:p" "I" 0.0002
"scalar" "Real" 25.0
"other" "V" 0.8
END
PSF"#,
                    )
                    .current_dir(run)
                    .status()
                    .unwrap();
                Ok(status.code().unwrap())
            })
            .unwrap();
        assert_eq!(result["ok"], true, "{result}");
        assert_eq!(
            result["metrics"],
            json!({"dc.divider.tap": 0.6, "dc.VSENSE:p": 0.0002, "dc.scalar": 25.0})
        );
        assert_eq!(read(&fixture.0.join("divider.scs")).unwrap(), source);
    }

    #[test]
    fn reads_real_spectre_ascii_evidence_in_each_simulation_mode() {
        let evidence =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/evidence/smic55_miller_ota/post");
        let root = Fixture::new();
        let run = root.0.join("run");
        fs::create_dir_all(run.join("psf")).unwrap();
        for (name, destination) in [
            ("spectre.log", "spectre.log"),
            ("bias.dc", "psf/op.dc"),
            ("openloop.ac", "psf/openloop.ac"),
        ] {
            fs::copy(evidence.join(name), run.join(destination)).unwrap();
        }
        let expected: Value =
            serde_json::from_str(&read(&evidence.join("metrics.json")).unwrap()).unwrap();
        let full = simulation_result(&root.0, &run, Mode::DcAcOpamp, Ok(0), &BTreeSet::new());
        assert_eq!(full["ok"], true, "{full}");
        assert_eq!(full["run_dir"], "run");
        assert_eq!(full["errors"], 0);
        assert_eq!(full["warnings"], 2);
        for (actual, reference, tolerance) in [
            ("vout_v", "vout_v", 1e-12),
            ("idd_a", "idd_a", 1e-12),
            ("low_freq_gain_db", "gain_db", 1e-9),
            ("ugf_hz", "ugb_hz", 1e-6),
            ("phase_margin_deg", "phase_margin_deg", 1e-9),
        ] {
            let actual = full["metrics"][actual].as_f64().unwrap();
            let expected = expected[reference].as_f64().unwrap();
            assert!(
                (actual - expected).abs() < tolerance,
                "{reference}: {actual} vs {expected}"
            );
        }
        let dc = simulation_result(&root.0, &run, Mode::DcOnly, Ok(0), &BTreeSet::new());
        assert_eq!(dc["dc_nodes"], full["dc_nodes"]);
        assert_eq!(
            dc["metrics"],
            json!({
                "vout_v": full["metrics"]["vout_v"], "idd_a": full["metrics"]["idd_a"]
            })
        );
        let raw = simulation_result(&root.0, &run, Mode::Raw, Ok(0), &BTreeSet::new());
        assert_eq!(raw["ok"], true);
        assert_eq!(raw["dc_nodes"], json!({}));
        assert_eq!(raw["metrics"], json!({}));
        let timed_out = simulation_result(&root.0, &run, Mode::Raw, Ok(124), &BTreeSet::new());
        assert_eq!(timed_out["ok"], false);
        assert!(timed_out["error"].as_str().unwrap().contains("124"));
    }

    #[test]
    fn diagnoses_both_rails_missing_output_and_supply_mirror_drops() {
        let bias_text = r#"HEADER
VALUE
"VDD:p" "I" -0.00015 PROP(
"units" "A"
)
"vdd" "V" 1.2
"vss" "V" 0
"vout" "V" 1.087
"XDUT.N_vdd_load_s" "V" 1.17
"XDUT.N_vss_load_s" "V" 0.02
"XDUT.N_mirror_first" "V" 0.75
"XDUT.N_mirror_second" "V" 0.69
END"#;
        let bias = parse_bias(bias_text).unwrap();
        assert_eq!(bias.idd_a, Some(0.00015));
        let report = operating_point(&bias, [0.45, 0.75], 1.2);
        assert_eq!(report["operating_point"], "drift");
        assert_eq!(report["findings"][0]["toward_rail"], "vdd");
        assert_eq!(report["findings"].as_array().unwrap().len(), 4);
        assert_eq!(report["ir_drops"][2]["worst_node"], "XDUT.N_mirror_second");
        assert!((report["ir_drops"][2]["drop_v"].as_f64().unwrap() - 0.06).abs() < 1e-12);
        assert_eq!(report["dc_node_sources"]["mirror"]["sample_count"], 2);

        let report = operating_point(
            &parse_bias(&bias_text.replace("1.087", "0.23")).unwrap(),
            [0.45, 0.75],
            1.2,
        );
        assert_eq!(report["findings"][0]["toward_rail"], "vss");
        let report = operating_point(
            &parse_bias("VALUE\n\"vout\" \"V\" 0.45\nEND\n").unwrap(),
            [0.45, 0.75],
            1.2,
        );
        assert_eq!(report["operating_point"], "nominal");
        let report = operating_point(&Bias::default(), [0.45, 0.75], 1.2);
        assert_eq!(report["operating_point"], "unknown");
        assert_eq!(report["findings"][0]["code"], "missing_vout");
    }
}

pub(crate) mod generic;
