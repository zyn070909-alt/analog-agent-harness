//! Local candidate artifacts only. No OA commands or signoff decisions.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, String>;

#[derive(Deserialize)]
struct AuthorizedZone {
    name: String,
    min_x_um: f64,
    min_y_um: f64,
    max_x_um: f64,
    max_y_um: f64,
    allowed_layers: Vec<String>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Edit {
    layer: String,
    bbox_um: [f64; 4],
    #[serde(default)]
    rule: String,
}
fn authorize<'a>(zones: &'a [AuthorizedZone], edit: &Edit) -> Result<&'a str> {
    let [x, y, r, t] = edit.bbox_um;
    if x >= r || y >= t || edit.layer.trim().is_empty() {
        return Err("Invalid rectangle or layer".into());
    }
    zones
        .iter()
        .find(|z| {
            !z.name.trim().is_empty()
                && z.min_x_um <= x
                && z.min_y_um <= y
                && r <= z.max_x_um
                && t <= z.max_y_um
                && z.allowed_layers.contains(&edit.layer)
        })
        .map(|z| z.name.as_str())
        .ok_or("Outside authorized zone or layer".into())
}
fn plan(zones: &[AuthorizedZone], edits: &[Edit], drc: bool) -> Result<Value> {
    let mut groups = BTreeMap::<(&str, &str), Vec<&Edit>>::new();
    let mut blocked = 0;
    for edit in edits {
        if drc && edit.rule.trim().is_empty() {
            return Err("DRC rule required".into());
        }
        match authorize(zones, edit) {
            Ok(zone) => groups.entry((&edit.rule, zone)).or_default().push(edit),
            Err(_) if drc => blocked += 1,
            Err(e) => return Err(e),
        }
    }
    let groups:Vec<_>=groups.into_iter().map(|((rule,zone),items)|json!({"rule":rule,"zone":zone,"repair_bounds":items,"action":"review and repair within listed rectangles, then rerun DRC"})).collect();
    Ok(
        json!({"groups":groups,"blocked":blocked,"remaining":if drc{edits.len()}else{0},"auto_signoff":false}),
    )
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn candidate(root: &Path, name: &str) -> Result<PathBuf> {
    let p = root.join(name);
    if !matches!(name.split('/').collect::<Vec<_>>().as_slice(),["ic_agent_runs",run,file] if !run.is_empty() && !file.is_empty())
        || p.to_string_lossy().contains("inv_fix_KMHIBp")
        || !matches!(
            p.extension().and_then(|s| s.to_str()),
            Some("json" | "il" | "cdl")
        )
        || !p.is_file()
        || p.canonicalize().map_err(|e| e.to_string())?.as_os_str() != p.as_os_str()
    {
        return Err("Expected a regular candidate artifact under ic_agent_runs/<run>/".into());
    }
    Ok(p)
}
fn replace(p: &Path, bytes: &[u8], hash: &str) -> Result<()> {
    if digest(bytes) != hash {
        return Err("Snapshot SHA-256 mismatch".into());
    }
    let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&tmp).map_err(|e| e.to_string())?;
    let result = file
        .write_all(bytes)
        .and_then(|_| file.sync_all())
        .and_then(|_| fs::rename(&tmp, p));
    if let Err(e) = result {
        let _ = fs::remove_file(tmp);
        return Err(e.to_string());
    }
    if digest(&fs::read(p).map_err(|e| e.to_string())?) != hash {
        return Err("Readback SHA-256 mismatch".into());
    }
    Ok(())
}
#[derive(Deserialize, Serialize)]
struct Snapshot {
    path: String,
    sha256: String,
    bytes: Vec<u8>,
}
#[derive(Deserialize, Default)]
pub(crate) struct Args {
    #[serde(default)]
    zones: Vec<AuthorizedZone>,
    #[serde(default)]
    edits: Vec<Edit>,
    #[serde(default)]
    paths: Vec<String>,
    #[serde(default)]
    checkpoint: String,
}
pub(crate) fn run(
    tool: &str,
    dir: &Path,
    ssh: Option<&str>,
    project: Option<&str>,
    a: Args,
) -> Result<Value> {
    let drc = tool == "layout_drc_plan";
    let patch = tool == "layout_patch";
    if drc || patch || tool == "layout_guard" {
        if !drc && a.edits.is_empty() {
            return Err("Missing edits".into());
        }
        let report = plan(&a.zones, &a.edits, drc)?;
        if !patch {
            return Ok(report);
        }
    }
    let root = crate::eda_flow::project_root(ssh, project)?;
    if tool == "layout_checkpoint_rollback" {
        if a.checkpoint.len() != 64 || !a.checkpoint.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("Invalid checkpoint".into());
        }
        let raw =
            fs::read(dir.join(format!("layout-{}", a.checkpoint))).map_err(|e| e.to_string())?;
        if digest(&raw) != a.checkpoint {
            return Err("Checkpoint SHA-256 mismatch".into());
        }
        let files: Vec<Snapshot> = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
        let paths = files
            .iter()
            .map(|f| candidate(&root, &f.path))
            .collect::<Result<Vec<_>>>()?;
        for (p, f) in paths.iter().zip(&files) {
            replace(p, &f.bytes, &f.sha256)?
        }
        return Ok(json!({"restored":files.len(),"verified":true}));
    }
    if a.paths.is_empty() {
        return Err("Missing candidate paths".into());
    }
    let mut files = Vec::new();
    for path in a.paths {
        let bytes = fs::read(candidate(&root, &path)?).map_err(|e| e.to_string())?;
        files.push(Snapshot {
            path,
            sha256: digest(&bytes),
            bytes,
        });
    }
    let raw = serde_json::to_vec(&files).map_err(|e| e.to_string())?;
    let id = digest(&raw);
    fs::write(dir.join(format!("layout-{id}")), raw).map_err(|e| e.to_string())?;
    if patch {
        if files.len() != 1 || !files[0].path.ends_with(".json") {
            return Err("Patch requires one JSON rectangle array".into());
        }
        let mut shapes: Vec<Edit> =
            serde_json::from_slice(&files[0].bytes).map_err(|e| e.to_string())?;
        shapes.extend(a.edits);
        let bytes = serde_json::to_vec_pretty(&shapes).map_err(|e| e.to_string())?;
        replace(&candidate(&root, &files[0].path)?, &bytes, &digest(&bytes))
            .map_err(|e| format!("{e}, checkpoint {id}"))?;
    }
    Ok(json!({"checkpoint":id,"patched":patch,"auto_signoff":false}))
}
pub(crate) fn schemas() -> Vec<Value> {
    [("layout_guard","Validate proposed rectangles inside declared zones",vec!["zones","edits"]),
 ("layout_drc_plan","Group Calibre violations by rule and zone. Each edit must include rule. Never signs off.",vec!["zones","edits"]),
 ("layout_checkpoint","Snapshot existing local candidate artifacts",vec!["paths"]),
 ("layout_patch","Checkpoint then append authorized rectangles to one local JSON rectangle array",vec!["paths","zones","edits"]),
 ("layout_checkpoint_rollback","Explicitly restore a session checkpoint and verify SHA-256",vec!["checkpoint"])].into_iter().map(|(name,description,required)|{
 let mut properties=json!({"paths":{"type":"array","items":{"type":"string"},"description":"ic_agent_runs/<run>/<file>.il, .json or .cdl"},"checkpoint":{"type":"string"},"zones":{"type":"array","items":{"type":"object","description":"name, min_x_um, min_y_um, max_x_um, max_y_um, allowed_layers (strings)"}},"edits":{"type":"array","items":{"type":"object","description":"layer, bbox_um [left,bottom,right,top], optional rule"}}});
 properties.as_object_mut().unwrap().retain(|k,_|required.contains(&k.as_str()));
 json!({"type":"function","function":{"name":name,"description":description,"parameters":{"type":"object","properties":properties,"required":required,"additionalProperties":false}}})
 }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn request() -> Value {
        json!({"zones":[{"name":"a","min_x_um":0,"min_y_um":0,"max_x_um":2,"max_y_um":2,"allowed_layers":["M1"]}],"edits":[{"layer":"M1","bbox_um":[0,0,2,2],"rule":"R"}],"paths":["ic_agent_runs/test/a.json"]})
    }
    #[test]
    fn bounds_layers_and_drc() {
        let mut v = request();
        let check = |v: Value, drc| {
            let a: Args = serde_json::from_value(v).unwrap();
            plan(&a.zones, &a.edits, drc)
        };
        assert!(check(v.clone(), false).is_ok());
        v["edits"][0]["bbox_um"][2] = json!(3);
        assert!(check(v.clone(), false).is_err());
        v = request();
        v["edits"][0]["layer"] = json!("M2");
        assert!(check(v.clone(), false).is_err());
        let item = request()["edits"][0].clone();
        v["edits"]
            .as_array_mut()
            .unwrap()
            .extend([item.clone(), item]);
        let report = check(v, true).unwrap();
        assert_eq!(report["blocked"], 1);
        assert_eq!(
            report["groups"][0]["repair_bounds"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(report["auto_signoff"], false);
    }
    #[test]
    fn guarded_patch_rollback_and_corruption() {
        let root = std::env::temp_dir().join(format!(
            "guard-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let dir = root.join("ic_agent_runs/test");
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.json");
        fs::write(&file, b"[]\n").unwrap();
        let call = |tool, v| {
            run(
                tool,
                &root,
                None,
                root.to_str(),
                serde_json::from_value(v).unwrap(),
            )
        };
        let mut bad = request();
        bad["edits"][0]["layer"] = json!("M2");
        assert!(call("layout_patch", bad).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"[]\n");
        let receipt = call("layout_patch", request()).unwrap();
        assert_ne!(fs::read(&file).unwrap(), b"[]\n");
        call("layout_checkpoint_rollback", receipt.clone()).unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"[]\n");
        fs::write(
            root.join(format!(
                "layout-{}",
                receipt["checkpoint"].as_str().unwrap()
            )),
            b"bad",
        )
        .unwrap();
        assert!(call("layout_checkpoint_rollback", receipt).is_err());
        for ext in ["il", "cdl"] {
            fs::write(dir.join(format!("a.{ext}")), [0xff, 0, 42]).unwrap();
        }
        let snap = call(
            "layout_checkpoint",
            json!({"paths":["ic_agent_runs/test/a.il","ic_agent_runs/test/a.cdl"]}),
        )
        .unwrap();
        for ext in ["il", "cdl"] {
            fs::write(dir.join(format!("a.{ext}")), "patched").unwrap();
        }
        call("layout_checkpoint_rollback", snap).unwrap();
        for ext in ["il", "cdl"] {
            assert_eq!(
                fs::read(dir.join(format!("a.{ext}"))).unwrap(),
                [0xff, 0, 42]
            );
        }
        fs::write(dir.join("inv_fix_KMHIBp.il"), "protected").unwrap();
        assert!(candidate(&root, "ic_agent_runs/test/inv_fix_KMHIBp.il").is_err());
        for name in ["link.json", "link.cdl"] {
            std::os::unix::fs::symlink(&file, dir.join(name)).unwrap();
            assert!(candidate(&root, &format!("ic_agent_runs/test/{name}")).is_err());
        }
        fs::remove_dir_all(root).unwrap();
    }
}
