use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const STRMOUT: &str = "/opt/cadence/IC231/bin/strmout";
const SI: &str = "/opt/cadence/IC231/bin/si";
const OCEAN: &str = "/opt/cadence/IC231/tools/dfII/bin/ocean";
const CALIBRE: &str = "/opt/mentor/v2023.2_16.9/aoi_cal_2023.2_16.9/bin/calibre";
pub(crate) const SPECTRE: &str = "/opt/cadence/SPECTRE231/bin/spectre";
const LAYER_MAP: &str = "smic11mmrf_1233/smic11mmrf_1233.layermap";
const DRC_DECK: &str = "finish_mpmmmlfy/drc/run.drc";
const LVS_DECK: &str = "inv_fixed_KMHIBp/checks/lvs_kfn38l8_/run.lvs";
const PEX_DECK: &str = "pex_inv_hx2gnw9p/run.svrf";
const PEX_RULES: &str = "/home/project/SMIC110MMRF/CZC/Calibre/PEX/SMIC_CalxRC_011MSRF_1233_1P5M_4Ic_1MTTc_ALPA_MIM15_V1.24_0/rulefiles/TYPICAL";
const TESTBENCH: &str = "day2_slow_jwmgorxd/netlist";
const REFERENCE_CDL: &str = "pex_inv_hx2gnw9p/source.cdl";
const REFERENCE_INPUTS: &str = "finish_mpmmmlfy/inputs.json";
const VDD: f64 = 1.2;
static NEXT_RUN: AtomicU64 = AtomicU64::new(0);

type Result<T> = std::result::Result<T, String>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PdkConfig {
    pdk_name: String,
    layermap: String,
    calibre: CalibreConfig,
    spectre: SpectreConfig,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CalibreConfig {
    drc_rule: Option<String>,
    lvs_rule: String,
    pex_mode: PexMode,
    pex_rule: Option<String>,
    xrc_dir: Option<String>,
    #[serde(default)]
    border_rule_prefixes: Vec<String>,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum PexMode {
    Smic110Xrc,
    Smic55Xrc,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpectreConfig {
    model_includes: Vec<ModelInclude>,
    temp_c: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelInclude {
    path: String,
    section: Option<String>,
}

impl PdkConfig {
    fn load(root: &Path) -> Result<Option<Self>> {
        let file = match crate::tracing_store::project() {
            Some(p) if p.pdk_config_path.is_some() => {
                let path = p.config();
                if !path.is_file() {
                    return Err("Missing project PDK config".into());
                }
                path
            }
            _ => root.join("ic_agent_pdk.json"),
        };
        match fs::read_to_string(&file) {
            Ok(text) => Self::parse(&text)
                .map(Some)
                .map_err(|error| format!("{}: {error}", file.display())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                // A dangling symlink is a broken configuration, not an absent one.
                match fs::symlink_metadata(&file) {
                    Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
                    _ => Err(format!("{}: {error}", file.display())),
                }
            }
            Err(error) => Err(format!("{}: {error}", file.display())),
        }
    }

    fn parse(text: &str) -> Result<Self> {
        let config: Self = serde_json::from_str(text).map_err(|error| error.to_string())?;
        if config.pdk_name.trim().is_empty() {
            return Err("pdk_name must be nonblank.".into());
        }
        if !Path::new(&config.layermap).is_absolute() {
            return Err("layermap must be an absolute path.".into());
        }
        let calibre = &config.calibre;
        for path in [&config.layermap, &calibre.lvs_rule]
            .into_iter()
            .chain(&calibre.drc_rule)
            .chain(&calibre.pex_rule)
            .chain(&calibre.xrc_dir)
            .chain(
                config
                    .spectre
                    .model_includes
                    .iter()
                    .map(|model| &model.path),
            )
        {
            if path.trim().is_empty() || path.contains(['"', '\\', '\n', '\r', '\0']) {
                return Err(format!("Invalid PDK path: {path:?}."));
            }
        }
        if calibre.pex_rule.is_some() != calibre.xrc_dir.is_some() {
            return Err("Configure pex_rule and xrc_dir together to enable PEX.".into());
        }
        if calibre
            .border_rule_prefixes
            .iter()
            .any(|prefix| prefix.trim().is_empty())
        {
            return Err("border_rule_prefixes must be nonblank.".into());
        }
        for section in config
            .spectre
            .model_includes
            .iter()
            .filter_map(|model| model.section.as_deref())
        {
            name(section).map_err(|_| format!("Invalid Spectre model section: {section:?}."))?;
        }
        if config
            .spectre
            .temp_c
            .is_some_and(|temp| !temp.is_finite() || temp < -273.15)
        {
            return Err("temp_c must be a finite temperature at or above absolute zero.".into());
        }
        Ok(config)
    }

    fn legacy_smic110(root: &Path) -> Self {
        Self {
            pdk_name: "smic11mmrf_1233".into(),
            layermap: root.join(LAYER_MAP).display().to_string(),
            calibre: CalibreConfig {
                drc_rule: Some(DRC_DECK.into()),
                lvs_rule: LVS_DECK.into(),
                pex_mode: PexMode::Smic110Xrc,
                pex_rule: Some(PEX_DECK.into()),
                xrc_dir: Some(PEX_RULES.into()),
                border_rule_prefixes: vec![],
            },
            spectre: SpectreConfig {
                model_includes: vec![],
                temp_c: None,
            },
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CalibreArgs {
    library: String,
    cell: String,
    view: Option<String>,
    stages: Option<Vec<Stage>>,
    source_cdl: Option<String>,
    timeout_secs: Option<u64>,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Stage {
    Drc,
    Lvs,
    Pex,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SpectreArgs {
    post_netlist: String,
    pre_netlist: Option<String>,
    cell: Option<String>,
    timeout_secs: Option<u64>,
}

fn name(value: &str) -> Result<&str> {
    if value.is_empty()
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
        || matches!(value, "." | "..")
    {
        return Err(format!("Invalid library, cell or view name: {value:?}."));
    }
    Ok(value)
}

fn deadline(timeout: Option<u64>) -> Result<Instant> {
    let timeout = timeout.unwrap_or(180);
    if !(1..=600).contains(&timeout) {
        return Err("timeout_secs must be between 1 and 600.".into());
    }
    Ok(Instant::now() + Duration::from_secs(timeout))
}

pub(crate) fn project_root(ssh: Option<&str>, project: Option<&str>) -> Result<PathBuf> {
    if ssh.is_some() {
        return Err("EDA verification tools require a local session on the Linux EDA host.".into());
    }
    let project = project.ok_or("Bind a local project to use EDA verification.")?;
    let root = fs::canonicalize(project).map_err(|e| format!("Cannot open project: {e}"))?;
    if !root.is_dir()
        || root.to_str().is_none()
        || root.to_string_lossy().contains(['"', '\\', '\n', '\r'])
    {
        return Err("The bound project must be a directory with a valid EDA path.".into());
    }
    Ok(root)
}

pub(crate) fn input(root: &Path, path: &Path) -> Result<PathBuf> {
    if path.is_absolute() || path.components().any(|c| c == Component::ParentDir) {
        return Err(format!(
            "Expected a relative path within the project: {}.",
            path.display()
        ));
    }
    project_file(root, &root.join(path))
}

pub(crate) fn project_file(root: &Path, path: &Path) -> Result<PathBuf> {
    let file = fs::canonicalize(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !file.starts_with(root) || !file.is_file() {
        return Err(format!(
            "Expected a regular file within the project: {}.",
            path.display()
        ));
    }
    Ok(file)
}

pub(crate) fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub(crate) fn write(path: &Path, text: &str) -> Result<()> {
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn copy(from: &Path, to: &Path) -> Result<()> {
    fs::copy(from, to)
        .map(|_| ())
        .map_err(|e| format!("{} to {}: {e}", from.display(), to.display()))
}

fn mkdir(path: &Path) -> Result<()> {
    fs::create_dir(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub(crate) fn run_dir(root: &Path, prefix: &str) -> Result<PathBuf> {
    let runs = root.join("ic_agent_runs");
    match fs::create_dir(&runs) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(format!("{}: {error}", runs.display())),
    }
    if !fs::symlink_metadata(&runs)
        .map_err(|e| e.to_string())?
        .is_dir()
    {
        return Err("ic_agent_runs must be a real project directory.".into());
    }
    loop {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let serial = NEXT_RUN.fetch_add(1, Ordering::Relaxed);
        let path = runs.join(format!("{prefix}_{stamp}_{}_{serial}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(format!("{}: {error}", path.display())),
        }
    }
}

pub(crate) fn execute(
    dir: &Path,
    log: &str,
    until: Instant,
    binary: &str,
    args: &[&str],
) -> Result<i32> {
    let path = dir.join(log);
    let mut file = File::options()
        .create_new(true)
        .write(true)
        .open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    writeln!(file, "Command: {binary} {args:?}").map_err(|e| e.to_string())?;
    let remaining = until.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        writeln!(file, "Flow deadline reached before starting command.")
            .map_err(|e| e.to_string())?;
        return Ok(124);
    }
    let stderr = file.try_clone().map_err(|e| e.to_string())?;
    let status = Command::new("/usr/bin/timeout")
        .args([
            "-k",
            "2s",
            &format!("{:.3}s", remaining.as_secs_f64()),
            binary,
        ])
        .args(args)
        .current_dir(dir)
        .env_remove("IC_AGENT_API_KEY")
        .env_remove("IC_AGENT_WEB_TOKEN")
        .stdin(Stdio::null())
        .stdout(file)
        .stderr(stderr)
        .status()
        .map_err(|e| format!("Cannot run {binary}: {e}. See {}.", path.display()))?;
    Ok(status.code().unwrap_or(128))
}

fn available(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0)
}

pub(crate) fn relative(root: &Path, path: &Path) -> PathBuf {
    path.strip_prefix(root)
        .expect("evidence is within the project")
        .to_path_buf()
}

fn local_cds_lib(root: &Path, run: &Path) -> Result<()> {
    let text = read(&root.join("cds.lib"))?;
    let mut local = String::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let target = match parts.next() {
            Some("DEFINE") => parts.nth(1),
            Some("INCLUDE" | "SOFTINCLUDE") => parts.next(),
            _ => None,
        };
        if let Some(target) = target.filter(|target| !target.starts_with(['$', '/', '~'])) {
            let start = line.find(target).expect("target came from this line");
            local.push_str(&line[..start]);
            local.push_str(&root.display().to_string());
            local.push('/');
            local.push_str(&line[start..]);
        } else {
            local.push_str(line);
        }
        local.push('\n');
    }
    write(&run.join("cds.lib"), &local)
}

#[derive(Clone)]
struct Subckt {
    name: String,
    ports: Vec<String>,
    spice: bool,
}

fn subckts(text: &str) -> Vec<Subckt> {
    let mut lines = text.lines().peekable();
    let mut found = Vec::new();
    while let Some(line) = lines.next() {
        let mut words = line.split_whitespace();
        let Some(keyword) = words.next() else {
            continue;
        };
        let spice = keyword.eq_ignore_ascii_case(".subckt");
        if !spice && !keyword.eq_ignore_ascii_case("subckt") {
            continue;
        }
        let Some(subckt) = words.next() else { continue };
        let mut ports = words.collect::<Vec<_>>().join(" ");
        while let Some(next) = lines.peek().map(|line| line.trim_start()) {
            if let Some(continuation) = next.strip_prefix('+') {
                ports.push(' ');
                ports.push_str(continuation);
                lines.next();
            } else if ports.ends_with('\\') {
                ports.pop();
                ports.push_str(next);
                lines.next();
            } else {
                break;
            }
        }
        let ports = ports
            .split(['$', ';'])
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .take_while(|port| !port.contains('=') && !port.eq_ignore_ascii_case("params:"))
            .map(|port| port.trim_matches(['(', ')', '"']).to_owned())
            .filter(|port| !port.is_empty())
            .collect();
        found.push(Subckt {
            name: subckt.to_owned(),
            ports,
            spice,
        });
    }
    found
}

fn find_subckt(text: &str, cell: Option<&str>) -> Result<Subckt> {
    let mut candidates = subckts(text)
        .into_iter()
        .filter(|item| cell.is_none_or(|cell| item.name.eq_ignore_ascii_case(cell)));
    let selected = candidates
        .next()
        .ok_or("No matching subcircuit declaration found.")?;
    if candidates.next().is_some() {
        return Err("Several subcircuits match. Specify a unique top-level cell.".into());
    }
    name(&selected.name)?;
    Ok(selected)
}

fn reference_source(root: &Path) -> Result<PathBuf> {
    let source = input(root, Path::new(REFERENCE_CDL))?;
    let manifest: Value = serde_json::from_str(&read(&root.join(REFERENCE_INPUTS))?)
        .map_err(|e| format!("Cannot read baseline input manifest: {e}"))?;
    let hash = format!(
        "{:x}",
        Sha256::digest(fs::read(&source).map_err(|e| e.to_string())?)
    );
    if manifest["source_cdl_sha256"].as_str() != Some(&hash) {
        return Err("Archived source CDL does not match its recorded SHA-256.".into());
    }
    Ok(source)
}

fn matching_file(root: &Path, candidates: &[PathBuf], cell: &str) -> Result<Option<PathBuf>> {
    for candidate in candidates {
        if candidate.exists() {
            let file = project_file(root, candidate)?;
            if find_subckt(&read(&file)?, Some(cell)).is_ok() {
                return Ok(Some(file));
            }
        }
    }
    Ok(None)
}

fn export_cdl(run: &Path, library: &str, cell: &str, until: Instant) -> Result<PathBuf> {
    let env = format!(
        r#"simLibName = "{library}"
simCellName = "{cell}"
simViewName = "schematic"
simSimulator = "auCdl"
simNotIncremental = 't
simReNetlistAll = nil
simViewList = '("auCdl" "schematic")
simStopList = '("auCdl")
hnlNetlistFileName = "exported.cdl"
resistorModel = ""
shortRES = 2000.0
preserveRES = 't
checkRESVAL = 't
checkRESSIZE = 'nil
preserveCAP = 't
checkCAPVAL = 't
checkCAPAREA = 'nil
preserveDIO = 't
checkDIOAREA = 't
checkDIOPERI = 'nil
checkCAPPERI = 'nil
simPrintInhConnAttributes = 'nil
checkScale = "meter"
checkLDD = 'nil
pinMAP = 'nil
preserveBangInNetlist = 'nil
shrinkFACTOR = 0.0
globalPowerSig = ""
globalGndSig = ""
displayPININFO = 't
preserveALL = 't
setEQUIV = ""
incFILE = ""
auCdlDefNetlistProc = "ansCdlSubcktCall"
allowNetNamesBeginningWithDigits = 'nil
"#
    );
    write(&run.join("si.env"), &env)?;
    let code = execute(
        run,
        "source_export.log",
        until,
        SI,
        &[".", "-batch", "-command", "netlist"],
    )?;
    let cdl = run.join("exported.cdl");
    if code != 0 || !available(&cdl) {
        return Err(format!("Schematic CDL export failed (exit {code}). See {}. Supply source_cdl if the cell has no schematic.", run.join("source_export.log").display()));
    }
    Ok(cdl)
}

fn locate_cdl(
    root: &Path,
    run: &Path,
    library: &str,
    cell: &str,
    until: Instant,
) -> Result<PathBuf> {
    let candidates = [
        root.join(library).join(cell).join("source.cdl"),
        root.join("netlist").join(format!("{cell}.cdl")),
        root.join(format!("{cell}.cdl")),
    ];
    if let Some(file) = matching_file(root, &candidates, cell)? {
        return Ok(file);
    }
    if let Ok(source) = reference_source(root) {
        let cdl = read(&source)?;
        let expected = format!("Library Name:  {library}");
        if cdl
            .lines()
            .any(|line| line.trim_start_matches('*').trim() == expected)
            && find_subckt(&cdl, Some(cell)).is_ok()
        {
            return Ok(source);
        }
    }
    export_cdl(run, library, cell, until)
}

fn replace_directive(text: &str, directive: &str, value: &str) -> Result<String> {
    let key = directive.split_whitespace().collect::<Vec<_>>();
    let mut replaced = 0;
    let mut output = String::new();
    for line in text.lines() {
        let mut words = line.split_whitespace();
        if key.iter().all(|key| {
            words
                .next()
                .is_some_and(|word| word.eq_ignore_ascii_case(key))
        }) {
            output.push_str(&format!("{directive} {value}"));
            replaced += 1;
        } else {
            output.push_str(line);
        }
        output.push('\n');
    }
    if replaced != 1 {
        return Err(format!(
            "Expected one {directive} in verified rule deck, found {replaced}."
        ));
    }
    Ok(output)
}

fn deck(template: &Path, gds: &Path, cell: &str, source: Option<&Path>) -> Result<String> {
    let mut text = read(template)?;
    text = replace_directive(&text, "LAYOUT PATH", &format!("\"{}\"", gds.display()))?;
    text = replace_directive(&text, "LAYOUT PRIMARY", &format!("\"{cell}\""))?;
    if let Some(source) = source {
        text = replace_directive(&text, "SOURCE PATH", &format!("\"{}\"", source.display()))?;
        text = replace_directive(&text, "SOURCE PRIMARY", &format!("\"{cell}\""))?;
    }
    Ok(text)
}

fn layout_header(gds: &Path, cell: &str) -> String {
    format!(
        "LAYOUT PATH \"{}\"\nLAYOUT PRIMARY \"{cell}\"\n",
        gds.display()
    )
}

fn lvs_header(gds: &Path, cell: &str, source: &Path) -> String {
    format!(
        "{}SOURCE PATH \"{}\"\nSOURCE PRIMARY \"{cell}\"\n",
        layout_header(gds, cell),
        source.display()
    )
}

// The wrapper supplies the run-specific options. Remove the vendor deck's
// defaults for the same options while preserving checks and conditional blocks.
fn configured_rule(dir: &Path, rule: &Path, overridden: &[&str]) -> Result<()> {
    let text = read(rule)?;
    let mut local = String::new();
    for line in text.lines() {
        let skip = overridden.iter().any(|directive| {
            let mut words = line.split_whitespace();
            directive.split_whitespace().all(|expected| {
                words
                    .next()
                    .is_some_and(|word| word.eq_ignore_ascii_case(expected))
            }) && !words
                .next()
                .is_some_and(|word| word.eq_ignore_ascii_case("OPTION"))
        });
        if !skip {
            // Retain the original rule directory for quoted relative includes.
            if let Some((_, path, rest)) = include_path(line) {
                let path = Path::new(path);
                if path.is_relative() {
                    let parent = rule.parent().ok_or("Missing rule directory.")?;
                    local.push_str(&format!(
                        "INCLUDE \"{}\"{rest}\n",
                        parent.join(path).display()
                    ));
                    continue;
                }
            }
            local.push_str(line);
            local.push('\n');
        }
    }
    write(&dir.join("pdk-rules.svrf"), &local)
}

fn smic55_xrc_deck(
    dir: &Path,
    rule: &Path,
    xrc: &Path,
    gds: &Path,
    cell: &str,
    source: &Path,
) -> Result<String> {
    let vendor = read(rule)?;
    // The vendor deck selects CCI in the extraction branch. Standalone xRC
    // needs the XRC query database. Keep the other conditional branch intact.
    let cci = "MASK SVDB DIRECTORY \"svdb\" CCI QUERY";
    let xrc_query = "MASK SVDB DIRECTORY \"svdb\" XRC QUERY";
    let mut local = String::new();
    let mut query_found = false;
    for line in vendor.lines() {
        let line = if line.trim().eq_ignore_ascii_case(cci) {
            query_found = true;
            xrc_query
        } else {
            query_found |= line.trim().eq_ignore_ascii_case(xrc_query);
            line
        };
        local.push_str(line);
        local.push('\n');
    }
    if !query_found {
        return Err(format!(
            "{} does not select an XRC or CCI query database.",
            rule.display()
        ));
    }
    write(&dir.join("pdk-xrc-local.lvs"), &local)?;
    let mut text = lvs_header(gds, cell, source);
    text.push_str("INCLUDE \"pdk-xrc-local.lvs\"\n");
    for file in ["rules.S", "rules.R", "rules.C"] {
        text.push_str(&format!("INCLUDE \"{}\"\n", xrc.join(file).display()));
    }
    text.push_str(&format!(
        "PEX NETLIST DISTRIBUTED \"{cell}.pex.scs\" SPECTRE SOURCE GROUND vss\n"
    ));
    Ok(text)
}

#[derive(Debug, PartialEq, Serialize)]
struct DrcCounts {
    total_violations: u64,
    border_violations: u64,
    core_violations: u64,
    rule_counts: BTreeMap<String, u64>,
}

fn parse_drc(report: &str, border_prefixes: Option<&[String]>) -> Result<DrcCounts> {
    let mut total = None;
    let mut rule_counts = BTreeMap::new();
    let mut by_cell = false;
    for line in report.lines().map(str::trim) {
        if line.starts_with("--- RULECHECK RESULTS STATISTICS (BY CELL)") {
            by_cell = true;
        }
        if let Some(rest) = line.strip_prefix("TOTAL DRC Results Generated:") {
            total = rest
                .split_whitespace()
                .next()
                .and_then(|value| value.parse::<u64>().ok());
        }
        if by_cell {
            continue;
        }
        if let Some((rule, value)) = line
            .strip_prefix("RULECHECK ")
            .and_then(|line| line.split_once("TOTAL Result Count"))
        {
            let rule = rule
                .split_whitespace()
                .next()
                .ok_or("DRC rule name missing.")?;
            let count = value
                .trim_start()
                .strip_prefix('=')
                .and_then(|rest| rest.split_whitespace().next())
                .and_then(|value| value.parse::<u64>().ok())
                .ok_or("Invalid DRC rule count.")?;
            if count > 0 && rule_counts.insert(rule.to_owned(), count).is_some() {
                return Err(format!("Duplicate DRC rule count for {rule}."));
            }
        }
    }
    let total = total.ok_or("DRC report has no completed total.")?;
    if rule_counts.values().sum::<u64>() != total {
        return Err("DRC rule counts do not reconcile with its reported total.".into());
    }
    let border = rule_counts
        .iter()
        .filter(|(rule, _)| {
            let rule = rule.to_ascii_uppercase();
            border_prefixes.map_or_else(
                || rule.starts_with("BD_") || rule.contains("BORDER"),
                |prefixes| {
                    prefixes.iter().any(|prefix| {
                        rule.get(..prefix.len())
                            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
                    })
                },
            )
        })
        .map(|(_, count)| count)
        .sum();
    Ok(DrcCounts {
        total_violations: total,
        border_violations: border,
        core_violations: total - border,
        rule_counts,
    })
}

fn parse_lvs(report: &str) -> &'static str {
    for line in report.lines() {
        for field in line
            .split('#')
            .skip(1)
            .take_while(|field| !field.contains('|'))
        {
            match field.trim() {
                "CORRECT" => return "CORRECT",
                "INCORRECT" => return "INCORRECT",
                "NOT COMPARED" | "ERROR" => return "ERROR",
                _ => {}
            }
        }
    }
    "ERROR"
}

fn include_path(line: &str) -> Option<(&str, &str, &str)> {
    let line = line.trim_start();
    let (keyword, value) = line.split_once(char::is_whitespace)?;
    if !(keyword.eq_ignore_ascii_case(".include") || keyword.eq_ignore_ascii_case("include")) {
        return None;
    }
    let value = value.trim_start();
    let (path, rest) = match value.as_bytes().first() {
        Some(b'"') => value[1..].split_once('"')?,
        Some(b'\'') => value[1..].split_once('\'')?,
        _ => value.split_once(char::is_whitespace).unwrap_or((value, "")),
    };
    Some((keyword, path, rest))
}

// Copy the include graph once, including includes inside subcircuits. All model-supplied
// netlist paths remain within the bound project, even through symlinks.
fn stage_netlist(
    root: &Path,
    from: &Path,
    dest: &Path,
    copied: &mut HashMap<PathBuf, String>,
) -> Result<()> {
    stage_netlist_with_models(root, from, dest, copied, false, None, None)
}

const PEX_INCLUDE_MARKER: &str = "__IC_AGENT_PEX__";

pub(crate) fn stage_spectre_netlist(
    root: &Path,
    from: &Path,
    dest: &Path,
    pex: Option<&Path>,
) -> Result<()> {
    stage_netlist_with_models(root, from, dest, &mut HashMap::new(), true, pex, None)
}

pub(crate) fn stage_inline(root: &Path, body: &str, dest: &Path) -> Result<()> {
    stage_netlist_with_models(
        root,
        &root.join(".inline.scs"),
        dest,
        &mut HashMap::new(),
        true,
        None,
        Some(body),
    )
}

fn stage_netlist_with_models(
    root: &Path,
    from: &Path,
    dest: &Path,
    copied: &mut HashMap<PathBuf, String>,
    allow_pdk_models: bool,
    pex: Option<&Path>,
    inline: Option<&str>,
) -> Result<()> {
    let local = dest
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Invalid netlist name.")?;
    copied.insert(from.to_path_buf(), local.to_owned());
    let mut pending_pex = pex;
    let mut staged = String::new();
    let source;
    let text = if let Some(body) = inline {
        body
    } else {
        source = read(from)?;
        &source
    };
    for line in text.lines() {
        if let Some((keyword, path, rest)) = include_path(line) {
            let candidate = if allow_pdk_models && path == PEX_INCLUDE_MARKER {
                pending_pex
                    .take()
                    .ok_or(
                        "Use one __IC_AGENT_PEX__ include in the testbench with pex_netlist_path.",
                    )?
                    .to_path_buf()
            } else {
                from.parent()
                    .ok_or("Missing netlist directory.")?
                    .join(path)
            };
            let include = match project_file(root, &candidate) {
                Ok(include) => include,
                Err(error) => {
                    let is_pdk_model = allow_pdk_models
                        && Path::new(path).is_absolute()
                        && PdkConfig::load(root)?.is_some_and(|pdk| {
                            pdk.spectre
                                .model_includes
                                .iter()
                                .any(|model| model.path == path)
                        });
                    if !is_pdk_model {
                        return Err(error);
                    }
                    staged.push_str(line);
                    staged.push('\n');
                    continue;
                }
            };
            if !copied.contains_key(&include) {
                let file = format!("include_{}.net", copied.len());
                stage_netlist_with_models(
                    root,
                    &include,
                    &dest.with_file_name(file),
                    copied,
                    allow_pdk_models,
                    None,
                    None,
                )?;
            }
            staged.push_str(&format!("{keyword} \"{}\"{rest}", copied[&include]));
        } else {
            staged.push_str(line);
        }
        staged.push('\n');
    }
    if pending_pex.is_some() {
        return Err(
            "The testbench needs an include named __IC_AGENT_PEX__ to use pex_netlist_path.".into(),
        );
    }
    write(dest, &staged)
}

fn count_rc(text: &str) -> (u64, u64) {
    let mut resistors = 0;
    let mut capacitors = 0;
    for line in text.lines() {
        let mut words = line.split_whitespace();
        if let Some(instance) = words.next().filter(|_| words.take(3).count() == 3) {
            match instance.as_bytes()[0].to_ascii_lowercase() {
                b'r' => resistors += 1,
                b'c' => capacitors += 1,
                _ => {}
            }
        }
    }
    (resistors, capacitors)
}

fn count_spectre_rc(text: &str) -> (u64, u64) {
    let mut counts = (0, 0);
    let mut statement = String::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if let Some(fragment) = line.strip_suffix('\\') {
            statement.push_str(fragment);
            statement.push(' ');
            continue;
        }
        statement.push_str(line);
        if let Some((_, model)) = statement
            .split_once('(')
            .and_then(|(_, rest)| rest.split_once(')'))
        {
            match model.split_whitespace().next() {
                Some("resistor") => counts.0 += 1,
                Some("capacitor") => counts.1 += 1,
                _ => {}
            }
        }
        statement.clear();
    }
    counts
}

fn pex_counts(top: &Path, count: fn(&str) -> (u64, u64)) -> Result<(u64, u64)> {
    fn visit(
        path: &Path,
        seen: &mut std::collections::HashSet<PathBuf>,
        count: fn(&str) -> (u64, u64),
    ) -> Result<(u64, u64)> {
        if !seen.insert(path.to_path_buf()) {
            return Ok((0, 0));
        }
        let text = read(path)?;
        let (mut r, mut c) = count(&text);
        for (_, child, _) in text.lines().filter_map(include_path) {
            let child = input(
                path.parent().ok_or("Missing PEX directory.")?,
                Path::new(child),
            )?;
            let (child_r, child_c) = visit(&child, seen, count)?;
            r += child_r;
            c += child_c;
        }
        Ok((r, c))
    }
    visit(top, &mut Default::default(), count)
}

pub(crate) fn run_calibre_flow(
    ssh: Option<&str>,
    project: Option<&str>,
    args: CalibreArgs,
) -> Result<Value> {
    let until = deadline(args.timeout_secs)?;
    let library = name(&args.library)?;
    let cell = name(&args.cell)?;
    let view = name(args.view.as_deref().unwrap_or("layout"))?;
    let root = project_root(ssh, project)?;
    let configured = PdkConfig::load(&root)?;
    let legacy = configured.is_none();
    let pdk = configured.unwrap_or_else(|| PdkConfig::legacy_smic110(&root));
    let calibre = &pdk.calibre;
    let stages = args.stages.unwrap_or_else(|| {
        let mut stages = Vec::new();
        if calibre.drc_rule.is_some() {
            stages.push(Stage::Drc);
        }
        stages.push(Stage::Lvs);
        if calibre.pex_rule.is_some() {
            stages.push(Stage::Pex);
        }
        stages
    });
    if stages.contains(&Stage::Drc) && calibre.drc_rule.is_none() {
        return Err("DRC requires calibre.drc_rule in ic_agent_pdk.json.".into());
    }
    if stages.contains(&Stage::Pex) && calibre.pex_rule.is_none() {
        return Err(
            "PEX requires calibre.pex_rule and calibre.xrc_dir in ic_agent_pdk.json.".into(),
        );
    }
    let override_cdl = args
        .source_cdl
        .as_deref()
        .map(|path| input(&root, Path::new(path)))
        .transpose()?;
    let run = run_dir(&root, &format!("calibre_{cell}"))?;
    local_cds_lib(&root, &run)?;
    let gds = run.join("layout.gds");
    let mut receipt = json!({"ok": false, "run_dir": relative(&root, &run), "gds_path": null});
    if !legacy {
        receipt["pdk_name"] = json!(pdk.pdk_name);
    }
    let mut stream_args = vec![
        "-library",
        library,
        "-topCell",
        cell,
        "-view",
        view,
        "-strmFile",
        "layout.gds",
        "-logFile",
        "strmout.log",
        "-layerMap",
        &pdk.layermap,
    ];
    if calibre.pex_mode == PexMode::Smic55Xrc {
        stream_args.extend(["-convertPin", "ignore", "-flattenPcells", "-flattenVias"]);
    }
    let code = execute(&run, "strmout_console.log", until, STRMOUT, &stream_args)?;
    receipt["strmout"] =
        json!({"exit_code": code, "log_path": relative(&root, &run.join("strmout_console.log"))});
    if code != 0 || !available(&gds) {
        receipt["error"] = json!("Stream-out failed or produced no GDS.");
        return Ok(receipt);
    }
    receipt["gds_path"] = json!(relative(&root, &gds));
    let mut ok = true;
    if let Some(rule) = calibre
        .drc_rule
        .as_deref()
        .filter(|_| stages.contains(&Stage::Drc))
    {
        let dir = run.join("drc");
        mkdir(&dir)?;
        let rule = root.join(rule);
        let text = if legacy {
            deck(&rule, &gds, cell, None)?
        } else {
            configured_rule(
                &dir,
                &rule,
                &[
                    "LAYOUT SYSTEM",
                    "DRC RESULTS DATABASE",
                    "DRC SUMMARY REPORT",
                ],
            )?;
            format!(
                "{}LAYOUT SYSTEM GDSII\nDRC RESULTS DATABASE \"drc.results\" ASCII\nDRC SUMMARY REPORT \"drc.summary\" REPLACE HIER\nINCLUDE \"pdk-rules.svrf\"\n",
                layout_header(&gds, cell)
            )
        };
        write(&dir.join("run.drc"), &text)?;
        let code = execute(
            &dir,
            "run.log",
            until,
            CALIBRE,
            &["-drc", "-hier", "run.drc"],
        )?;
        let report = dir.join("drc.summary");
        let mut drc = json!({"exit_code": code, "report_path": relative(&root, &report),
            "total_violations": null, "border_violations": null, "core_violations": null, "rule_counts": null});
        let prefixes = (!legacy).then_some(calibre.border_rule_prefixes.as_slice());
        match read(&report).and_then(|text| parse_drc(&text, prefixes)) {
            Ok(counts) => {
                ok &= code == 0 && counts.core_violations == 0;
                drc.as_object_mut()
                    .unwrap()
                    .extend(json!(counts).as_object().unwrap().clone());
            }
            Err(error) => {
                ok = false;
                drc["error"] = json!(error);
            }
        }
        receipt["drc"] = drc;
    }
    let mut source = None;
    if stages.contains(&Stage::Lvs) || stages.contains(&Stage::Pex) {
        let original =
            override_cdl.map_or_else(|| locate_cdl(&root, &run, library, cell, until), Ok);
        match original.and_then(|original| {
            find_subckt(&read(&original)?, Some(cell))?;
            let file = run.join("source.cdl");
            stage_netlist(&root, &original, &file, &mut HashMap::new())?;
            Ok((original, file))
        }) {
            Ok((original, file)) => {
                receipt["source_cdl"] = json!(relative(&root, &original));
                source = Some(file);
            }
            Err(error) => {
                receipt["error"] = json!(error);
                return Ok(receipt);
            }
        }
    }
    if stages.contains(&Stage::Lvs) {
        let dir = run.join("lvs");
        mkdir(&dir)?;
        let source = source.as_deref().ok_or("Missing staged source CDL.")?;
        let rule = root.join(&calibre.lvs_rule);
        let text = if legacy {
            let text = deck(&rule, &gds, cell, Some(source))?;
            let text = replace_directive(&text, "MASK SVDB DIRECTORY", "\"svdb\" QUERY")?;
            replace_directive(&text, "LVS REPORT", "\"lvs.report\"")?
        } else {
            configured_rule(
                &dir,
                &rule,
                &[
                    "LAYOUT PATH",
                    "LAYOUT PRIMARY",
                    "LAYOUT SYSTEM",
                    "SOURCE PATH",
                    "SOURCE PRIMARY",
                    "SOURCE SYSTEM",
                    "LVS REPORT",
                ],
            )?;
            format!(
                "{}LAYOUT SYSTEM GDSII\nSOURCE SYSTEM SPICE\nLVS REPORT \"lvs.report\"\nINCLUDE \"pdk-rules.svrf\"\n",
                lvs_header(&gds, cell, source)
            )
        };
        write(&dir.join("run.lvs"), &text)?;
        let code = execute(
            &dir,
            "run.log",
            until,
            CALIBRE,
            &["-lvs", "-hier", "run.lvs"],
        )?;
        let report = dir.join("lvs.report");
        let result = if code == 0 {
            read(&report).map_or("ERROR", |text| parse_lvs(&text))
        } else {
            "ERROR"
        };
        ok &= code == 0 && result == "CORRECT";
        receipt["lvs"] =
            json!({"exit_code": code, "result": result, "report_path": relative(&root, &report)});
    }
    if let Some(rule) = calibre
        .pex_rule
        .as_deref()
        .filter(|_| stages.contains(&Stage::Pex))
    {
        let dir = run.join("pex");
        mkdir(&dir)?;
        let source = source.as_deref().ok_or("Missing staged source CDL.")?;
        let rule = root.join(rule);
        let xrc = root.join(
            calibre
                .xrc_dir
                .as_deref()
                .ok_or("Missing xRC rule directory.")?,
        );
        let (text, netlist_name, count): (_, _, fn(&str) -> (u64, u64)) = match calibre.pex_mode {
            PexMode::Smic110Xrc => (
                deck(&rule, &gds, cell, Some(source))?,
                "distributed.dist".to_owned(),
                count_rc,
            ),
            PexMode::Smic55Xrc => (
                smic55_xrc_deck(&dir, &rule, &xrc, &gds, cell, source)?,
                format!("{cell}.pex.scs"),
                count_spectre_rc,
            ),
        };
        write(&dir.join("run.svrf"), &text)?;
        let hcell = xrc.join("hcell_list");
        let xcell = xrc.join("xcell_list");
        let spice = if calibre.pex_mode == PexMode::Smic55Xrc {
            format!("svdb/{cell}.sp")
        } else {
            format!("./svdb/{cell}.sp")
        };
        let mut code = execute(
            &dir,
            "01_lvs_database.log",
            until,
            CALIBRE,
            &[
                "-lvs",
                "-hier",
                "-hcell",
                &hcell.to_string_lossy(),
                "-spice",
                &spice,
                "run.svrf",
            ],
        )?;
        let mut pex = json!({});
        if code == 0 {
            let lvs = read(&dir.join("lvs.rep")).map_or("ERROR", |text| parse_lvs(&text));
            pex["extraction_lvs"] = json!(lvs);
            if lvs == "CORRECT" {
                code = execute(
                    &dir,
                    "02_extract_rc.log",
                    until,
                    CALIBRE,
                    &[
                        "-xrc",
                        "-pdb",
                        "-rcc",
                        "-xcell",
                        &xcell.to_string_lossy(),
                        "run.svrf",
                    ],
                )?;
                if code == 0 {
                    code = execute(
                        &dir,
                        "03_write_netlist.log",
                        until,
                        CALIBRE,
                        &["-xrc", "-fmt", "-all", "run.svrf"],
                    )?;
                }
            }
        }
        let netlist = dir.join(netlist_name);
        pex["exit_code"] = json!(code);
        pex["netlist_path"] = Value::Null;
        pex["resistor_count"] = Value::Null;
        pex["capacitor_count"] = Value::Null;
        if code == 0 && available(&netlist) {
            match pex_counts(&netlist, count) {
                Ok((r, c)) => {
                    pex["netlist_path"] = json!(relative(&root, &netlist));
                    pex["resistor_count"] = json!(r);
                    pex["capacitor_count"] = json!(c);
                }
                Err(error) => pex["error"] = json!(error),
            }
        } else {
            pex["error"] = json!("PEX did not produce a complete distributed netlist.");
        }
        ok &= !pex["netlist_path"].is_null();
        receipt["pex"] = pex;
    }
    receipt["ok"] = json!(ok);
    Ok(receipt)
}

#[derive(Clone, Copy)]
struct Sample {
    time: f64,
    input: f64,
    output: f64,
}

fn read_wave(path: &Path) -> Result<Vec<Sample>> {
    let mut samples = Vec::new();
    for line in read(path)?.lines() {
        let values = line
            .split_whitespace()
            .map(|word| word.replace(['D', 'd'], "e").parse::<f64>())
            .collect::<std::result::Result<Vec<_>, _>>();
        if let Ok(values) = values {
            if let [time, input, output] = values[..] {
                if values.iter().all(|value| value.is_finite()) {
                    samples.push(Sample {
                        time,
                        input,
                        output,
                    });
                }
            }
        }
    }
    if samples.len() < 20 || samples.windows(2).any(|pair| pair[0].time >= pair[1].time) {
        return Err(format!(
            "Expected increasing three-column waveform data in {}.",
            path.display()
        ));
    }
    Ok(samples)
}

fn crossings(
    samples: &[Sample],
    column: fn(Sample) -> f64,
    threshold: f64,
    rising: bool,
) -> Vec<f64> {
    samples
        .windows(2)
        .filter_map(|pair| {
            let (a, b) = (column(pair[0]), column(pair[1]));
            let hit = if rising {
                a < threshold && threshold <= b
            } else {
                a > threshold && threshold >= b
            };
            hit.then(|| pair[0].time + (threshold - a) * (pair[1].time - pair[0].time) / (b - a))
        })
        .collect()
}

fn median(mut values: Vec<f64>) -> Option<f64> {
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    let value = *values.get(mid)?;
    Some(if values.len() % 2 == 0 {
        (values[mid - 1] + value) / 2.0
    } else {
        value
    })
}

#[derive(Debug, Serialize)]
struct Metrics {
    voh_v: Option<f64>,
    vol_v: Option<f64>,
    tphl_ns: Option<f64>,
    tplh_ns: Option<f64>,
    rise_ns: Option<f64>,
    fall_ns: Option<f64>,
}

const METRIC_KEYS: [&str; 6] = ["voh_v", "vol_v", "tphl_ns", "tplh_ns", "rise_ns", "fall_ns"];

fn measure(samples: &[Sample], vdd: f64) -> Metrics {
    let mut events = Vec::new();
    for rising in [true, false] {
        events.extend(
            crossings(samples, |sample| sample.input, 0.5 * vdd, rising)
                .into_iter()
                .map(|time| (time, rising)),
        );
    }
    events.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut plateaus = [vec![], vec![]];
    let mut delays = [vec![], vec![]];
    let mut durations = [vec![], vec![]];
    let last_time = samples.last().map_or(0.0, |sample| sample.time);
    let output_edges = [true, false].map(|rising| {
        [0.1, 0.5, 0.9]
            .map(|fraction| crossings(samples, |sample| sample.output, fraction * vdd, rising))
    });
    // Drop the initial input pair. Measure the first opposite output edges within each
    // remaining input half-period and use the last 20% of that period for the plateau.
    for (index, &(start, input_rises)) in events.iter().enumerate().skip(2) {
        let end = events.get(index + 1).map_or(last_time, |event| event.0);
        let polarity = usize::from(input_rises);
        let find_edge = |edges: &[f64]| {
            edges
                .get(edges.partition_point(|&t| t < start))
                .copied()
                .filter(|&t| t < end)
        };
        let [low, half, high] = output_edges[polarity]
            .each_ref()
            .map(|edges| find_edge(edges));
        if let Some(half) = half {
            delays[polarity].push((half - start) * 1e9);
        }
        if let (Some(low), Some(high)) = (low, high) {
            let elapsed = if input_rises { low - high } else { high - low };
            if elapsed >= 0.0 {
                durations[polarity].push(elapsed * 1e9);
            }
        }
        let plateau = samples
            .iter()
            .filter(|s| start + 0.8 * (end - start) <= s.time && s.time < end)
            .map(|s| s.output)
            .collect();
        if let Some(value) = median(plateau) {
            plateaus[polarity].push(value);
        }
    }
    let [voh_v, vol_v] = plateaus.map(median);
    let [tplh_ns, tphl_ns] = delays.map(median);
    let [rise_ns, fall_ns] = durations.map(median);
    Metrics {
        voh_v,
        vol_v,
        tphl_ns,
        tplh_ns,
        rise_ns,
        fall_ns,
    }
}

pub(crate) fn simulation_counts(log: &str) -> Result<(u64, u64)> {
    let summary = log
        .lines()
        .rev()
        .find_map(|line| line.trim().strip_prefix("spectre completes with "))
        .ok_or("Spectre log lacks its completion summary.")?;
    let mut words = summary.split_whitespace();
    let errors = words
        .next()
        .and_then(|value| value.parse().ok())
        .ok_or("Invalid Spectre error count.")?;
    let warnings = words
        .nth(1)
        .and_then(|value| value.parse().ok())
        .ok_or("Invalid Spectre warning count.")?;
    Ok((errors, warnings))
}

fn testbench_ports(subckt: &Subckt) -> Result<Vec<&'static str>> {
    let signals = subckt.ports.iter().map(|port| match port.to_ascii_lowercase().as_str() {
        "gnd" => Ok("0"),
        "in" => Ok("vin"),
        "out" => Ok("vout"),
        "vdd" => Ok("net3"),
        _ => Err(format!("Unsupported DUT port {port:?}. The SMIC110 inverter fixture needs gnd, in, out and vdd.")),
    }).collect::<Result<Vec<_>>>()?;
    if signals.len() != 4
        || !["0", "vin", "vout", "net3"]
            .iter()
            .all(|signal| signals.contains(signal))
    {
        return Err("The SMIC110 inverter fixture needs one each of gnd, in, out and vdd.".into());
    }
    Ok(signals)
}

fn make_testbench(template: &str, replacement: Option<&Subckt>) -> Result<String> {
    let original = find_subckt(template, Some("inv_yn_day2"))?;
    testbench_ports(&original)?;
    let Some(subckt) = replacement else {
        return Ok(format!("{template}\nsave vin vout\n"));
    };
    let mut text = String::new();
    let mut in_dut = false;
    let mut replaced = false;
    let mut instance = false;
    for line in template.lines() {
        let mut words = line.split_whitespace();
        if words.next() == Some("subckt") && words.next() == Some("inv_yn_day2") {
            in_dut = true;
            replaced = true;
            if subckt.spice {
                text.push_str(
                    "simulator lang=spice\n.include \"dut.net\"\nsimulator lang=spectre\n",
                );
            } else {
                text.push_str("include \"dut.net\"\n");
            }
        } else if in_dut {
            if line.split_whitespace().next() == Some("ends") {
                in_dut = false;
            }
        } else if line.trim_start().starts_with("I0 (") {
            instance = true;
            text.push_str(&format!(
                "I0 ({}) {}\n",
                testbench_ports(subckt)?.join(" "),
                subckt.name
            ));
        } else {
            text.push_str(line);
            text.push('\n');
        }
    }
    if in_dut || !replaced || !instance {
        return Err("Could not replace the verified testbench DUT block and instance.".into());
    }
    text.push_str("\nsave vin vout\n");
    Ok(text)
}

fn configure_testbench(root: &Path, template: &str, config: &SpectreConfig) -> Result<String> {
    let mut result = String::new();
    let mut includes_written = false;
    let mut temperature_written = false;
    for line in template.lines() {
        if !config.model_includes.is_empty()
            && include_path(line).is_some_and(|(_, path, _)| Path::new(path).is_absolute())
        {
            if !includes_written {
                for model in &config.model_includes {
                    let path = root.join(&model.path);
                    let section = model
                        .section
                        .as_ref()
                        .map_or_else(String::new, |section| format!(" section={section}"));
                    result.push_str(&format!("include \"{}\"{section}\n", path.display()));
                }
                includes_written = true;
            }
            continue;
        }
        if let Some(temp) = config.temp_c {
            if let Some(start) = line.find(" temp=") {
                let value = &line[start + " temp=".len()..];
                let end = value.find(char::is_whitespace).unwrap_or(value.len());
                result.push_str(&format!(
                    "{} temp={temp}{}\n",
                    &line[..start],
                    &value[end..]
                ));
                temperature_written = true;
                continue;
            }
        }
        result.push_str(line);
        result.push('\n');
    }
    if !includes_written && !config.model_includes.is_empty() {
        return Err("The inverter testbench has no model includes to replace.".into());
    }
    if !temperature_written && config.temp_c.is_some() {
        return Err("The inverter testbench has no temp option to replace.".into());
    }
    Ok(result)
}

fn locate_pre(root: &Path, post: &Path, cell: &str) -> Result<PathBuf> {
    let folder = post.parent().ok_or("Missing post-netlist directory.")?;
    let candidates = [
        folder.join("pre.scs"),
        folder.join("source.cdl"),
        folder.parent().unwrap_or(folder).join("source.cdl"),
        root.join("netlist").join(format!("{cell}.scs")),
        root.join(format!("{cell}.scs")),
        root.join(format!("{cell}.cdl")),
    ];
    if let Some(file) = matching_file(root, &candidates, cell)? {
        return Ok(file);
    }
    if let Ok(file) = reference_source(root) {
        if find_subckt(&read(&file)?, Some(cell)).is_ok() {
            return Ok(file);
        }
    }
    Err("No matching pre-layout netlist found. Supply pre_netlist.".into())
}

fn simulate(root: &Path, dir: &Path, until: Instant) -> Result<Value> {
    let evidence = |file: &str| relative(root, &dir.join(file));
    let mut result = json!({
        "input_path": evidence("input.scs"), "log_path": evidence("spectre.out"),
        "console_log_path": evidence("spectre_console.log"), "waveform_path": null,
        "voh_v": null, "vol_v": null, "tphl_ns": null, "tplh_ns": null,
        "rise_ns": null, "fall_ns": null, "errors": null, "warnings": null
    });
    let code = execute(
        dir,
        "spectre_console.log",
        until,
        SPECTRE,
        &["input.scs", "-raw", "./psf", "+log", "./spectre.out"],
    )?;
    result["exit_code"] = json!(code);
    let (errors, warnings) =
        match read(&dir.join("spectre.out")).and_then(|log| simulation_counts(&log)) {
            Ok(counts) => counts,
            Err(error) => {
                result["error"] = json!(error);
                return Ok(result);
            }
        };
    result["errors"] = json!(errors);
    result["warnings"] = json!(warnings);
    if code != 0 || errors != 0 {
        result["error"] = json!("Spectre did not complete successfully.");
        return Ok(result);
    }
    let script = format!(
        r#"openResults("{dir}/psf")
selectResult('tran)
ocnPrint(?output "{dir}/waves.txt" ?numberNotation 'scientific ?precision 12 ?width 24 getData("vin" ?result 'tran) getData("vout" ?result 'tran))
exit()
"#,
        dir = dir.display()
    );
    write(&dir.join("export.ocn"), &script)?;
    let code = execute(
        dir,
        "wave_export.log",
        until,
        OCEAN,
        &["-nograph", "-restore", "export.ocn"],
    )?;
    result["wave_export_log_path"] = json!(evidence("wave_export.log"));
    result["wave_export_exit_code"] = json!(code);
    if code != 0 {
        result["error"] = json!("OCEAN waveform export failed.");
        return Ok(result);
    }
    let rows = match read_wave(&dir.join("waves.txt")) {
        Ok(rows) => rows,
        Err(error) => {
            result["error"] = json!(error);
            return Ok(result);
        }
    };
    let csv = dir.join("waves.csv");
    let mut writer = io::BufWriter::new(File::create(&csv).map_err(|e| e.to_string())?);
    writeln!(writer, "time_s,vin_V,vout_V").map_err(|e| e.to_string())?;
    for row in &rows {
        writeln!(
            writer,
            "{:.12e},{:.12e},{:.12e}",
            row.time, row.input, row.output
        )
        .map_err(|e| e.to_string())?;
    }
    writer.flush().map_err(|e| e.to_string())?;
    result["waveform_path"] = json!(evidence("waves.csv"));
    result["raw_waveform_path"] = json!(evidence("waves.txt"));
    result
        .as_object_mut()
        .unwrap()
        .extend(json!(measure(&rows, VDD)).as_object().unwrap().clone());
    Ok(result)
}

pub(crate) fn run_spectre_compare(
    ssh: Option<&str>,
    project: Option<&str>,
    args: SpectreArgs,
) -> Result<Value> {
    let until = deadline(args.timeout_secs)?;
    let root = project_root(ssh, project)?;
    if let Some(cell) = args.cell.as_deref() {
        name(cell)?;
    }
    let post = input(&root, Path::new(&args.post_netlist))?;
    let post_top = find_subckt(&read(&post)?, args.cell.as_deref())?;
    testbench_ports(&post_top)?;
    let explicit = args.pre_netlist.is_some();
    let pre = match args.pre_netlist.as_deref() {
        Some(path) => input(&root, Path::new(path))?,
        None => locate_pre(&root, &post, &post_top.name)?,
    };
    if pre == post {
        return Err("Pre-layout and post-layout must be different netlists.".into());
    }
    let pre_text = read(&pre)?;
    let pre_top = find_subckt(&pre_text, Some(&post_top.name)).or_else(|error| {
        if explicit {
            find_subckt(&pre_text, None)
        } else {
            Err(error)
        }
    })?;
    let fixture = root.join(TESTBENCH);
    let original = read(&fixture.join("input.scs"))?;
    let archived_pre = !explicit
        && reference_source(&root).is_ok_and(|reference| {
            fs::read(reference).is_ok_and(|reference| reference == pre_text.as_bytes())
        });
    if archived_pre {
        let manifest: Value = serde_json::from_str(&read(&root.join(REFERENCE_INPUTS))?)
            .map_err(|e| format!("Cannot read baseline input manifest: {e}"))?;
        let hash = format!("{:x}", Sha256::digest(original.as_bytes()));
        if manifest["original_testbench_sha256"].as_str() != Some(&hash) {
            return Err("Archived testbench does not match its recorded SHA-256.".into());
        }
    }
    let original = match PdkConfig::load(&root)? {
        Some(pdk) => configure_testbench(&root, &original, &pdk.spectre)?,
        None => original,
    };
    let run = run_dir(&root, "spectre")?;
    let pre_dir = run.join("pre");
    let post_dir = run.join("post");
    for (dir, dut_file, dut) in [
        (&pre_dir, &pre, (!archived_pre).then_some(&pre_top)),
        (&post_dir, &post, Some(&post_top)),
    ] {
        mkdir(dir)?;
        copy(&fixture.join("ade_e.scs"), &dir.join("ade_e.scs"))?;
        if dut.is_some() {
            stage_netlist(&root, dut_file, &dir.join("dut.net"), &mut HashMap::new())?;
        }
        write(&dir.join("input.scs"), &make_testbench(&original, dut)?)?;
    }
    let mut pre_result = simulate(&root, &pre_dir, until)?;
    pre_result["source_netlist"] = json!(relative(&root, &pre));
    pre_result["uses_archived_spectre_dut"] = json!(archived_pre);
    let mut post_result = simulate(&root, &post_dir, until)?;
    post_result["source_netlist"] = json!(relative(&root, &post));
    let mut delta = serde_json::Map::new();
    for key in METRIC_KEYS {
        delta.insert(
            key.into(),
            json!(post_result[key]
                .as_f64()
                .zip(pre_result[key].as_f64())
                .map(|(a, b)| a - b)),
        );
    }
    let ok = delta.values().all(Value::is_number)
        && [&pre_result, &post_result]
            .iter()
            .all(|r| r["error"].is_null());
    Ok(
        json!({"ok": ok, "cell": post_top.name, "run_dir": relative(&root, &run),
        "pre": pre_result, "post": post_result, "delta": delta}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdk_config_validates_paths_options_and_pex_mode() {
        let config = json!({
            "pdk_name": "smic55llrf_121825",
            "layermap": "/pdk/map",
            "calibre": {"lvs_rule": "/pdk/run.lvs", "pex_mode": "smic55_xrc"},
            "spectre": {"model_includes": [{"path": "/pdk/models.scs", "section": "tt"}], "temp_c": 27.0}
        });
        let parsed = PdkConfig::parse(&config.to_string()).unwrap();
        assert!(matches!(parsed.calibre.pex_mode, PexMode::Smic55Xrc));
        assert!(parsed.calibre.drc_rule.is_none());
        assert_eq!(parsed.spectre.temp_c, Some(27.0));
        for (path, bad) in [
            ("/pdk_name", json!(" ")),
            ("/layermap", json!("relative/map")),
            ("/calibre/lvs_rule", json!("bad\npath")),
            ("/calibre/pex_mode", json!("unknown_xrc")),
            ("/spectre/temp_c", json!(-300.0)),
            ("/spectre/model_includes/0/section", json!("tt\ninclude")),
        ] {
            let mut invalid = config.clone();
            *invalid.pointer_mut(path).unwrap() = bad;
            assert!(PdkConfig::parse(&invalid.to_string()).is_err(), "{path}");
        }
        for (field, value) in [
            ("xrc_dir", json!("/pdk/xrc")),
            ("unexpected", json!(true)),
            ("border_rule_prefixes", json!([""])),
        ] {
            let mut invalid = config.clone();
            invalid["calibre"][field] = value;
            assert!(PdkConfig::parse(&invalid.to_string()).is_err(), "{field}");
        }
    }

    #[test]
    fn pdk_config_absence_uses_legacy_and_malformed_config_errors() {
        let root = std::env::temp_dir().join(format!(
            "ic-agent-pdk-test-{}-{}",
            std::process::id(),
            NEXT_RUN.fetch_add(1, Ordering::Relaxed)
        ));
        mkdir(&root).unwrap();
        assert!(PdkConfig::load(&root).unwrap().is_none());
        let legacy = PdkConfig::legacy_smic110(&root);
        assert_eq!(Path::new(&legacy.layermap), root.join(LAYER_MAP));
        assert!(matches!(legacy.calibre.pex_mode, PexMode::Smic110Xrc));
        write(&root.join("ic_agent_pdk.json"), "{broken").unwrap();
        assert!(PdkConfig::load(&root).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn smic55_counts_spectre_devices_across_xrc_include_files_once() {
        let root = std::env::temp_dir().join(format!(
            "ic-agent-spectre-pex-test-{}-{}",
            std::process::id(),
            NEXT_RUN.fetch_add(1, Ordering::Relaxed)
        ));
        mkdir(&root).unwrap();
        let top = root.join("amp.pex.scs");
        write(
            &top,
            r#"simulator lang=spectre
include "amp.pex.scs.pex"
subckt amp ( in out vss )
Cmisleading ( in out vss ) mos
include "amp.pex.scs.amp.pxi"
ends amp
"#,
        )
        .unwrap();
        write(
            &root.join("amp.pex.scs.pex"),
            r#"// r0 ( 1 0 ) resistor r=100
subckt PM_amp ( 1 2 )
r55 ( 1 2 ) resistor r=2.94715
res2 ( 2 \
 0 ) resistor r=0.1
ends PM_amp
"#,
        )
        .unwrap();
        write(
            &root.join("amp.pex.scs.amp.pxi"),
            r#"include "amp.pex.scs.pex"
x_PM_amp ( in out ) PM_amp
cc_1 ( in vss ) capacitor c=1e-15
"#,
        )
        .unwrap();
        assert_eq!(pex_counts(&top, count_spectre_rc).unwrap(), (2, 1));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn drc_separates_border_and_core_and_reconciles_totals() {
        let report = "TOTAL DRC Results Generated:     52 (58)\n\
            RULECHECK GT_7 ... TOTAL Result Count = 7 (9)\n\
            RULECHECK BD_1 ... TOTAL Result Count = 1 (1)\n\
            RULECHECK BORDER_W ... TOTAL Result Count = 44 (48)\n\
            RULECHECK M3_1 ... TOTAL Result Count = 0 (0)\n";
        let counts = parse_drc(report, None).unwrap();
        assert_eq!(
            (
                counts.total_violations,
                counts.border_violations,
                counts.core_violations
            ),
            (52, 45, 7)
        );
        assert_eq!(counts.rule_counts["GT_7"], 7);
        let hierarchical = format!(
            "{report}\n--- RULECHECK RESULTS STATISTICS (BY CELL)\n    RULECHECK GT_7 ... TOTAL Result Count = 7 (9)\n"
        );
        assert_eq!(parse_drc(&hierarchical, None).unwrap(), counts);
        assert!(parse_drc(&report.replace("52", "53"), None).is_err());
    }

    #[test]
    fn lvs_uses_the_first_comparison_banner() {
        assert_eq!(parse_lvs("# # INCORRECT # |\n# # CORRECT # |"), "INCORRECT");
        assert_eq!(
            parse_lvs("some note: INCORRECT\n# # CORRECT # |"),
            "CORRECT"
        );
        assert_eq!(parse_lvs("# # NOT COMPARED # |"), "ERROR");
        assert_eq!(parse_lvs("CORRECT"), "ERROR");
    }

    #[test]
    fn pex_counts_elements_in_included_files() {
        let temp = std::env::temp_dir().join(format!(
            "ic-agent-pex-test-{}-{}",
            std::process::id(),
            NEXT_RUN.fetch_add(1, Ordering::Relaxed)
        ));
        mkdir(&temp).unwrap();
        let main = temp.join("distributed.dist");
        write(
            &main,
            ".include \"distributed.dist.pex\"\n.include child.pxi\n* C99 1 0 2f\n",
        )
        .unwrap();
        write(
            &temp.join("distributed.dist.pex"),
            ".subckt PAR 1 2\nr1 1 2 3\nC0 1 0 1f\n.ends\n",
        )
        .unwrap();
        write(
            &temp.join("child.pxi"),
            "cc_1 1 0 2f\n+ ignore this line\nX1 1 2 PAR\n",
        )
        .unwrap();
        assert_eq!(pex_counts(&main, count_rc).unwrap(), (1, 2));
        fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn inverter_wave_metrics_interpolate_and_skip_first_input_pair() {
        let samples = [
            (0., 0., 1.),
            (1., 1., 1.),
            (2., 1., 0.),
            (9., 1., 0.),
            (10., 0., 0.),
            (11., 0., 1.),
            (19., 0., 1.),
            (20., 1., 1.),
            (21., 1., 1.),
            (23., 1., 0.),
            (27., 1., 0.),
            (28., 1., 0.),
            (29., 1., 0.),
            (30., 0., 0.),
            (32., 0., 0.),
            (36., 0., 1.),
            (39., 0., 1.),
            (40., 0., 1.),
        ]
        .map(|(time, input, output)| Sample {
            time: time * 1e-9,
            input,
            output,
        });
        let m = measure(&samples, 1.0);
        for (actual, expected) in [
            (m.voh_v, 1.),
            (m.vol_v, 0.),
            (m.tphl_ns, 2.5),
            (m.tplh_ns, 4.5),
            (m.rise_ns, 3.2),
            (m.fall_ns, 1.6),
        ] {
            assert!((actual.unwrap() - expected).abs() < 1e-10);
        }
    }
}
