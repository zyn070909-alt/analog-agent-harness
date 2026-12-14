//! Opt-in SMIC55 Miller profile. All EDA calls run in this process via the Rust adapters.
use crate::{bridge, eda_flow as eda, optimizer, spectre_tools as sim};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
type Result<T> = std::result::Result<T, String>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    min_gain_db: f64,
    min_ugf_hz: f64,
    min_pm_deg: f64,
    target_vout_range: [f64; 2],
}
pub(crate) fn schema() -> Value {
    json!({"type":"function","function":{"name":"run_miller_closure","description":"For explicit SMIC55 Miller physical optimization requests only. Diagnose the R5 baseline, screen 8 MP3/CC candidates, place and route a fresh OA layout, run LVS, PEX, DRC, Spectre and compare bias. One call performs all stages. Never repeat for a review hold. Requires local lab profile.","parameters":{"type":"object","additionalProperties":false,"required":["min_gain_db","min_ugf_hz","min_pm_deg","target_vout_range"],"properties":{"min_gain_db":{"type":"number"},"min_ugf_hz":{"type":"number"},"min_pm_deg":{"type":"number"},"target_vout_range":{"type":"array","items":{"type":"number"},"minItems":2,"maxItems":2}}}}})
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Candidate {
    mp3_width_um: f64,
    compensation_length_um: f64,
}

pub(crate) fn demo_tools() -> [Value; 5] {
    [
        json!({"type":"function","function":{"name":"inspect_miller_baseline",
            "description":"Read the configured Miller baseline and target checks. Use before choosing a candidate for the Miller design demo.",
            "parameters":schema()["function"]["parameters"]}}),
        json!({"type":"function","function":{"name":"simulate_miller_candidate",
            "description":"Evaluate one model-selected Miller candidate in a fresh Spectre pre-layout run. Returns measured metrics. Use those metrics to choose the next candidate.",
            "parameters":{"type":"object","additionalProperties":false,
                "required":["mp3_width_um","compensation_length_um"],
                "properties":{"mp3_width_um":{"type":"number","minimum":35,"maximum":46},
                    "compensation_length_um":{"type":"number","minimum":15,"maximum":30}}}}}),
        stage_tool("build_miller_layout", "Build and read back a fresh Virtuoso OA layout from a successful pre-layout candidate observation.", false),
        stage_tool("extract_miller_layout", "Run LVS and PEX on a successful build_miller_layout observation.", false),
        stage_tool("simulate_miller_extracted", "Simulate a successful extract_miller_layout observation and evaluate post-layout targets.", true),
    ]
}

fn stage_tool(name: &str, description: &str, targets: bool) -> Value {
    let mut parameters = if targets {
        schema()["function"]["parameters"].clone()
    } else {
        json!({"type":"object","additionalProperties":false,"required":[],"properties":{}})
    };
    parameters["properties"]["sequence"] = json!({"type":"integer","minimum":1,
        "description":"Observation sequence number of the prerequisite tool result in this session."});
    parameters["required"].as_array_mut().unwrap().push(json!("sequence"));
    json!({"type":"function","function":{"name":name,"description":description,"parameters":parameters}})
}

pub(crate) fn inspect_baseline(ssh: Option<&str>, project: Option<&str>, a: Request) -> Result<Value> {
    let (_, profile) = bound_profile(ssh, project)?;
    let mut input: Value = serde_json::from_str(&read(&profile.join("base.json"))?)
        .map_err(|e| e.to_string())?;
    input["min_gain_db"] = json!(a.min_gain_db);
    input["min_ugf_hz"] = json!(a.min_ugf_hz);
    input["min_pm_deg"] = json!(a.min_pm_deg);
    input["target_vout_range"] = json!(a.target_vout_range);
    let result = sim::diagnose_postlayout(ssh, project, decode(input)?)?;
    require(result["ok"] == true, "Baseline simulation invalid")?;
    Ok(json!({"metrics":result["metrics"],"checks":result["target_checks"],
        "evaluation":"baseline_post_layout"}))
}

pub(crate) fn simulate_candidate(ssh: Option<&str>, project: Option<&str>, a: Candidate) -> Result<Value> {
    bound_profile(ssh, project)?;
    let w = a.mp3_width_um;
    let l = a.compensation_length_um;
    require((35.0..=46.0).contains(&w) && (15.0..=30.0).contains(&l), "Candidate outside template envelope")?;
    let result = simulate_pre(ssh, project, w, l)?;
    require(result["ok"] == true, "Candidate Spectre simulation failed")?;
    Ok(json!({"candidate_id":result["run_dir"],"run_dir":result["run_dir"],
        "evaluation":"candidate_pre_layout","mp3_width_um":w,"compensation_length_um":l,
        "metrics":result["metrics"],"warnings":result["warnings"]}))
}

fn simulate_pre(ssh: Option<&str>, project: Option<&str>, w: f64, l: f64) -> Result<Value> {
    sim::run_spectre_sim(ssh, project, decode(json!({
        "mode":"dc_ac_opamp",
        "netlist_path":"ic_agent_runs/zyn_miller_selfhealed_r3/work/pre_cand.scs",
        "param_overrides":{"mp3w":format!("{w}u"),"cclf":format!("{l}u"),"ccnf":"220"}
    }))?)
}

fn decode<T: serde::de::DeserializeOwned>(v: Value) -> Result<T> {
    serde_json::from_value(v).map_err(|e| e.to_string())
}
fn read(p: &Path) -> Result<String> {
    fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}
fn require(ok: bool, msg: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(msg.into())
    }
}
fn ports(deck: &str, cell: &str) -> Result<String> {
    let line = deck
        .lines()
        .find(|l| l.split_whitespace().take(2).eq(["subckt", cell]))
        .ok_or("Missing extracted subckt")?;
    let pins = line
        .split_once('(')
        .and_then(|(_, r)| r.split_once(')'))
        .ok_or("Malformed PEX ports")?
        .0;
    let mut names: Vec<_> = pins.split_whitespace().collect();
    let order = names.join(" ");
    names.sort();
    require(
        names == ["ibias", "vdd", "vinn", "vinp", "vout", "vss"],
        "Unexpected PEX ports",
    )?;
    Ok(order)
}
fn dimensions(o: &Value) -> Result<(f64, f64)> {
    let w = o["best_params"]["mp3w"]
        .as_f64()
        .ok_or("Missing MP3 width")?;
    let l = o["best_params"]["cclf"]
        .as_f64()
        .ok_or("Missing compensation length")?;
    require(
        o["screening_only"] == true
            && o["device_bindings"] == json!({"mp3w":"MP3.w","cclf":"XCC.lf"})
            && (35.0..=46.0).contains(&w)
            && (15.0..=30.0).contains(&l),
        "Invalid screening or outside template envelope",
    )?;
    Ok((w, l))
}
struct Run {
    dir: PathBuf,
    profile: PathBuf,
    cell: String,
}
impl Run {
    fn template(&self, file: &str) -> Result<String> {
        Ok(read(&self.profile.join(file))?.replace("miller_auto_6djw60qt", &self.cell))
    }
    fn record(&self, key: &str, v: &Value) -> Result<()> {
        eda::write(&self.dir.join(format!("{key}.json")), &v.to_string())?;
        eda::write(&self.dir.join("stage.tmp"), key)?;
        fs::rename(self.dir.join("stage.tmp"), self.dir.join("stage")).map_err(|e| e.to_string())
    }
    fn flow(&self, root: &Path, a: Request) -> Result<Value> {
        let project = root.to_str();
        let c = &self.cell;
        let dir = &self.dir;
        let [lo, hi] = a.target_vout_range;
        require(
            lo >= 0.0 && lo < hi && hi <= 1.2 && a.min_ugf_hz > 0.0,
            "Invalid targets",
        )?;
        let mut diag: Value =
            serde_json::from_str(&self.template("base.json")?).map_err(|e| e.to_string())?;
        diag["min_gain_db"] = json!(a.min_gain_db);
        diag["min_pm_deg"] = json!(a.min_pm_deg);
        diag["min_ugf_hz"] = json!(a.min_ugf_hz);
        diag["target_vout_range"] = json!([lo, hi]);
        let base = sim::diagnose_postlayout(None, project, decode(diag.clone())?)?;
        self.record("baseline", &base)?;
        require(base["ok"] == true, "Baseline simulation invalid")?;
        let mut search: Value =
            serde_json::from_str(&self.template("search.json")?).map_err(|e| e.to_string())?;
        search["constraints"] = json!([{"metric":"low_freq_gain_db","op":">=","target":a.min_gain_db},{"metric":"ugf_hz","op":">=","target":a.min_ugf_hz},{"metric":"phase_margin_deg","op":">=","target":a.min_pm_deg},{"metric":"vout_v","op":"between","min":lo,"max":hi}]);
        search["max_trials"] = json!(8);
        let opt = optimizer::optimize_circuit_params(None, project, decode(search)?)?;
        self.record("screen", &opt)?;
        let (w, l) = dimensions(&opt)?;
        let layout = self.build(root, w, l)?;
        let pre = simulate_pre(None, project, w, l)?;
        self.record("pre", &pre)?;
        require(pre["ok"] == true, "Pre-layout simulation failed")?;
        let cal = self.extract(root, &layout)?;
        self.check_drc(root, &cal)?;
        let (post, pex) = self.simulate_post(root, &cal)?;
        diag["pre_dir"] = pre["run_dir"].clone();
        diag["post_dir"] = post["run_dir"].clone();
        diag["layout_cell"] = json!(c);
        diag["drc_summary"] = json!(eda::relative(root, &dir.join("drc_CAL.SUM")));
        diag["pex_dir"] = json!(eda::relative(root, pex.parent().unwrap()));
        let report = sim::diagnose_postlayout(None, project, decode(diag)?)?;
        self.record("diagnosis", &report)?;
        let result = json!({"ok":true,"cell":c,"run_dir":eda::relative(root,dir),"screening_trials":opt["trials_run"],"best_params_um":opt["best_params"],"screen_pass":opt["criteria_met"],"baseline_metrics":base["metrics"],"pre":pre["metrics"],"post":report["metrics"],"warnings":[pre["warnings"],post["warnings"]],"lvs":cal["lvs"]["result"],"pex":cal["pex"],"post_pass":report["targets_met"],"checks":report["target_checks"],"review":report["candidate_review"],"promoted":false,"signoff":false});
        self.record("summary", &result)?;
        Ok(result)
    }

    fn build(&self, root: &Path, w: f64, l: f64) -> Result<Value> {
        let project = root.to_str();
        let c = &self.cell;
        let dir = &self.dir;
        let lib = "AnalogHarnessOpamp_G1hXDs0F";
        let view = [lib.to_owned(), c.clone(), "layout".into()];
        let apply = |key: &str, code: String| -> Result<Value> {
            let file = dir.join(format!("{key}.il"));
            eda::write(&file, &code)?;
            let r = bridge::eval_skill(
                None,
                project,
                &format!(
                    "(load {})",
                    bridge::skill_string(file.to_str().ok_or("Non UTF8 path")?)
                ),
                Some(&view),
                false,
                120,
            )?;
            self.record(key, &r)?;
            require(r["ok"] == true, "Bridge failed")?;
            Ok(r)
        };
        let pins = |key: &str| -> Result<Value> {
            let r = bridge::extract_pins(
                None,
                project,
                decode(
                    json!({"library":lib,"cell":c,"view":"layout","include_pcell_parameters":true}),
                )?,
            )?;
            self.record(key, &r)?;
            Ok(r["instances"].clone())
        };
        apply(
            "place",
            self.template("place.il")?
                .replace("40e-6", &format!("{w}e-6"))
                .replace("20e-6", &format!("{l}e-6"))
                .replace("29.710000", &format!("{:.6}", 19.71 + l / 2.0)),
        )?;
        let before = pins("pins")?;
        let devices = before.as_array().ok_or("Missing pins")?;
        require(devices.len() == 9, "Expected nine devices")?;
        let inst = |name: &str| {
            devices
                .iter()
                .find(|d| d["name"] == name)
                .ok_or("Missing device")
        };
        for (name, param, x) in [("MP3", "fw", w), ("CC", "lr", l)] {
            let actual = inst(name)?["pcell_parameters"][param]["value"]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .ok_or("PCell parameter missing")?;
            require((actual * 1e6 - x).abs() < 1e-6, "PCell size mismatch")?;
        }
        let x = inst("CC")?["pins"]
            .as_array()
            .and_then(|p| p.iter().find(|k| k["terminal"] == "MINUS"))
            .and_then(|p| p["center_um"][0].as_f64())
            .ok_or("Missing capacitor port")?;
        require(
            (x - 19.81 - l).abs() < 0.001,
            "Capacitor moved outside route envelope",
        )?;
        let mut draw = self.template("draw.il")?.replace(
            "99.414000",
            &format!(
                "{:.6}",
                inst("MP3")?["bbox_um"][3]
                    .as_f64()
                    .ok_or("Missing MP3 bounds")?
            ),
        );
        for offset in [-0.11, 0.09, -0.05, 0.05, 0.0] {
            draw = draw.replace(
                &format!("{:.6}", 39.81 + offset),
                &format!("{:.6}", x + offset),
            );
        }
        let routed = apply("route", draw)?;
        require(
            routed["verification"]["ports"]
                .as_array()
                .is_some_and(|p| p.len() == 6)
                && pins("readback")? == before,
            "OA readback mismatch",
        )?;
        let cdl = dir.join("source.cdl");
        eda::write(
            &cdl,
            &self.template("source.cdl")?
                .replace("W=40u", &format!("W={w}u"))
                .replace("lf=20u", &format!("lf={l}u")),
        )?;
        Ok(json!({"cell":c,"library":lib,"layout_run":eda::relative(root,dir),
            "mp3_width_um":w,"compensation_length_um":l,"source_cdl":eda::relative(root,&cdl),
            "verified_readback":true}))
    }

    fn extract(&self, root: &Path, layout: &Value) -> Result<Value> {
        let project = root.to_str();
        let c = &self.cell;
        let lib = &layout["library"];
        let cdl = &layout["source_cdl"];
        let cal = eda::run_calibre_flow(
            None,
            project,
            decode(
                json!({"library":lib,"cell":c,"source_cdl":cdl,"stages":["lvs","pex"],"timeout_secs":300}),
            )?,
        )?;
        self.record("calibre", &cal)?;
        require(
            cal["lvs"]["result"] == "CORRECT"
                && cal["pex"]["extraction_lvs"] == "CORRECT"
                && cal["ok"] == true,
            "LVS or extraction failed",
        )?;
        Ok(cal)
    }

    fn check_drc(&self, root: &Path, cal: &Value) -> Result<()> {
        let c = &self.cell;
        let dir = &self.dir;
        let gds = eda::input(root, Path::new(cal["gds_path"].as_str().ok_or("No GDS")?))?;
        fs::copy(gds, dir.join("layout.gds")).map_err(|e| e.to_string())?;
        let mut deck = fs::read(self.profile.join("run.drc")).map_err(|e| e.to_string())?;
        let tag = b"miller_auto_6djw60qt";
        let positions: Vec<_> = deck
            .windows(tag.len())
            .enumerate()
            .filter_map(|(i, x)| (x == tag).then_some(i))
            .collect();
        require(positions.len() == 1, "Expected one DRC primary")?;
        deck.splice(positions[0]..positions[0] + tag.len(), c.bytes());
        fs::write(dir.join("run.drc"), deck).map_err(|e| e.to_string())?;
        require(
            eda::execute(
                dir,
                "drc.log",
                Instant::now() + Duration::from_secs(360),
                "calibre",
                &["-drc", "-hier", "run.drc"],
            )? == 0,
            "DRC execution failed",
        )?;
        Ok(())
    }

    fn simulate_post(&self, root: &Path, cal: &Value) -> Result<(Value, PathBuf)> {
        let project = root.to_str();
        let c = &self.cell;
        let dir = &self.dir;
        let pex = eda::input(
            root,
            Path::new(cal["pex"]["netlist_path"].as_str().ok_or("Missing PEX")?),
        )?;
        let order = ports(&eda::read(&pex)?, c)?;
        let post_path = dir.join("post.scs");
        eda::write(
            &post_path,
            &self.template("post.scs")?.replace(
                "XDUT (vdd vss ibias vout vinn vinp)",
                &format!("XDUT ({order})"),
            ),
        )?;
        let post = sim::run_spectre_sim(
            None,
            project,
            decode(
                json!({"mode":"dc_ac_opamp","netlist_path":eda::relative(root,&post_path),"pex_netlist_path":eda::relative(root,&pex)}),
            )?,
        )?;
        self.record("post", &post)?;
        require(post["ok"] == true, "Post-layout simulation failed")?;
        Ok((post, pex))
    }
}
fn bound_profile(ssh: Option<&str>, project: Option<&str>) -> Result<(PathBuf, PathBuf)> {
    let root = eda::project_root(ssh, project)?;
    let profile = PathBuf::from(
        std::env::var_os("IC_AGENT_MILLER_PROFILE").ok_or("Miller profile disabled")?,
    );
    require(
        profile.is_absolute()
            && read(&profile.join("project"))?.trim() == root.to_str().unwrap_or(""),
        "Profile/project mismatch",
    )?;
    Ok((root, profile))
}

pub(crate) fn run(ssh: Option<&str>, project: Option<&str>, args: Request) -> Result<Value> {
    let (root, profile) = bound_profile(ssh, project)?;
    let run = new_run(&root, profile)?;
    run.flow(&root, args)
        .map_err(|e| format!("{}: {e}", run.dir.display()))
}

fn new_run(root: &Path, profile: PathBuf) -> Result<Run> {
    let dir = eda::run_dir(root, "miller")?;
    let cell = format!("ma_{}", dir.file_name().unwrap().to_string_lossy().split('_').nth(1).unwrap());
    Ok(Run { dir, cell, profile })
}

fn layout_run(root: &Path, profile: PathBuf, result: &Value) -> Result<Run> {
    let cdl = result["source_cdl"].as_str().ok_or("Missing layout source CDL")?;
    let dir = eda::input(root, Path::new(cdl))?.parent().ok_or("Missing layout run directory")?.to_owned();
    let cell = result["cell"].as_str().ok_or("Missing layout cell")?.to_owned();
    Ok(Run { dir, cell, profile })
}

pub(crate) fn build_candidate(ssh: Option<&str>, project: Option<&str>, pre: &Value) -> Result<Value> {
    let (root, profile) = bound_profile(ssh, project)?;
    let candidate: Candidate = decode(json!({"mp3_width_um":pre["mp3_width_um"],
        "compensation_length_um":pre["compensation_length_um"]}))?;
    let run = new_run(&root, profile)?;
    let mut result = run.build(&root, candidate.mp3_width_um, candidate.compensation_length_um)
        .map_err(|e| format!("{}: {e}", run.dir.display()))?;
    result["pre_run"] = pre["run_dir"].clone();
    Ok(result)
}

pub(crate) fn extract_candidate(ssh: Option<&str>, project: Option<&str>, layout: &Value) -> Result<Value> {
    let (root, profile) = bound_profile(ssh, project)?;
    let run = layout_run(&root, profile, layout)?;
    let _lock = stage_lock(&run.dir)?;
    let receipt = run.dir.join("calibre.json");
    let cal = match crate::runtime::read_json::<Value>(&receipt)? {
        Some(cal) if cal["ok"] == true && cal["lvs"]["result"] == "CORRECT"
            && cal["pex"]["extraction_lvs"] == "CORRECT" => cal,
        _ => run.extract(&root, layout)?,
    };
    Ok(json!({"layout":layout,"lvs":cal["lvs"]["result"],"pex_netlist":cal["pex"]["netlist_path"]}))
}

fn stage_lock(dir: &Path) -> Result<fs::File> {
    let file = fs::OpenOptions::new().create(true).truncate(false).read(true).write(true)
        .open(dir.join("pipeline.lock")).map_err(|e| e.to_string())?;
    file.try_lock().map_err(|e| format!("Layout stage is locked: {e}"))?;
    Ok(file)
}

pub(crate) fn verify_candidate(ssh: Option<&str>, project: Option<&str>, extracted: &Value, targets: Request) -> Result<Value> {
    let (root, profile) = bound_profile(ssh, project)?;
    let layout = &extracted["layout"];
    let run = layout_run(&root, profile, layout)?;
    let _lock = stage_lock(&run.dir)?;
    let (post, pex) = run.simulate_post(&root, &json!({"pex":{"netlist_path":extracted["pex_netlist"]}}))?;
    let mut input: Value = serde_json::from_str(&run.template("base.json")?).map_err(|e| e.to_string())?;
    input["min_gain_db"] = json!(targets.min_gain_db);
    input["min_pm_deg"] = json!(targets.min_pm_deg);
    input["min_ugf_hz"] = json!(targets.min_ugf_hz);
    input["target_vout_range"] = json!(targets.target_vout_range);
    input["pre_dir"] = layout["pre_run"].clone();
    input["post_dir"] = post["run_dir"].clone();
    input["pex_dir"] = json!(eda::relative(&root, pex.parent().unwrap()));
    input["layout_cell"] = Value::Null;
    input["drc_summary"] = Value::Null;
    let report = sim::diagnose_postlayout(ssh, project, decode(input)?)?;
    require(report["ok"] == true, "Post-layout measurements invalid")?;
    run.record("diagnosis", &report)?;
    Ok(json!({"cell":run.cell,"layout_run":layout["layout_run"],"post_run":post["run_dir"],
        "lvs":extracted["lvs"],"metrics":report["metrics"],"checks":report["target_checks"],
        "targets_met":report["targets_met"],"review":report["candidate_review"],"signoff":false}))
}
#[test]
fn ordered_ports() {
    assert_eq!(
        ports("subckt x ( vss vdd vinn vinp vout ibias )", "x").unwrap(),
        "vss vdd vinn vinp vout ibias"
    );
    assert!(ports("subckt x ( vss vdd )", "x").is_err());
}
#[test]
fn rejects_unverified() {
    assert!(dimensions(&json!({"best_params":{"mp3w":40,"cclf":20}})).is_err());
}
