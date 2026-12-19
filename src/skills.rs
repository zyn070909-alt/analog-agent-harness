use crate::runtime::{read_json, state_root, write_json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

pub(crate) const BASIC_OPAMP: &str = "basic-opamp";
const OTA: &str = "ota-5t-sim";
const BASIC_OPAMP_MARKDOWN: &str = include_str!("../skills/basic-opamp/SKILL.md");

#[derive(Deserialize, Serialize)]
pub(crate) struct Skill {
    pub name: String,
    pub description: String,
    #[serde(default)]
    manifest: Option<Manifest>,
    pub markdown: String,
}

pub(crate) type Installed = BTreeMap<String, Skill>;

#[derive(Deserialize)]
struct Metadata {
    name: String,
    description: String,
}

pub fn catalog() -> Result<Value, String> {
    catalog_in(&state_root()?)
}

pub fn install(source: &str) -> Result<Value, String> {
    install_in(&state_root()?, source)
}

pub fn install_bundled(name: &str) -> Result<Value, String> {
    let skill = bundled(name)?;
    save_install(&state_root()?, skill)
}

pub fn remove(name: &str) -> Result<Value, String> {
    remove_in(&state_root()?, name)
}

fn catalog_in(root: &Path) -> Result<Value, String> {
    let installed = installed(root)?;
    let package = bundled(BASIC_OPAMP)?;
    let mut entries = vec![entry(&package, installed.contains_key(BASIC_OPAMP))];
    entries.push(entry(&bundled(OTA)?, installed.contains_key(OTA)));
    entries.extend(
        installed
            .values()
            .filter(|skill| skill.name != BASIC_OPAMP && skill.name != OTA)
            .map(|skill| entry(skill, true)),
    );
    Ok(json!(entries))
}

#[derive(Serialize, Deserialize)]
struct Manifest {
    id: String,
    version: String,
    entry: String,
    pdk_support: Vec<String>,
    requires: Vec<String>,
    permissions: Vec<String>,
    input_schema: serde_json::Map<String, Value>,
    output_schema: serde_json::Map<String, Value>,
}
fn attach(mut skill: Skill, raw: &str) -> Result<Skill, String> {
    let m: Manifest =
        serde_json::from_str(raw).map_err(|e| format!("Invalid manifest.json: {e}"))?;
    if m.id != skill.name
        || m.entry != "SKILL.md"
        || m.version.trim().is_empty()
        || m.requires
            .iter()
            .chain(&m.permissions)
            .chain(&m.pdk_support)
            .any(|v| v.trim().is_empty())
    {
        return Err("Invalid manifest identity, version, entry or list value".into());
    }
    skill.manifest = Some(m);
    Ok(skill)
}
fn entry(skill: &Skill, installed: bool) -> Value {
    let bundled = matches!(skill.name.as_str(), BASIC_OPAMP | OTA);
    let mut data = json!({"id":skill.name,"name":skill.name,"description":skill.description,"installed":installed,
 "category":if skill.name==OTA{"simulation"}else{"design"},
 "source":if bundled{"bundled"}else{"local"},
 "path":if installed{format!("skills/installed.json#{}",skill.name)}else{format!("skills/{}/SKILL.md",skill.name)},
 "trust_level":"docs_only","missing_capabilities":[],"requires":[],"permissions":[],"pdk_support":[]});
    if let Some(m) = &skill.manifest {
        data.as_object_mut()
            .unwrap()
            .extend(json!(m).as_object().unwrap().clone());
        let missing: Vec<_> = m
            .requires
            .iter()
            .filter(|c| !matches!(c.as_str(), "pdk.lookup" | "sim.spectre" | "subagent.sizing"))
            .collect();
        data["missing_capabilities"] = json!(missing);
        data["trust_level"] = json!(if bundled { "bundled" } else { "untrusted" });
    }
    data
}
fn bundled(name: &str) -> Result<Skill, String> {
    let (md, manifest) = match name {
        BASIC_OPAMP => (
            BASIC_OPAMP_MARKDOWN,
            include_str!("../skills/basic-opamp/manifest.json"),
        ),
        OTA => (
            include_str!("../skills/ota-5t-sim/SKILL.md"),
            include_str!("../skills/ota-5t-sim/manifest.json"),
        ),
        _ => return Err(format!("Unknown bundled skill: {name}")),
    };
    attach(parse(md.into())?, manifest)
}

pub(crate) fn install_in(root: &Path, source: &str) -> Result<Value, String> {
    if source == BASIC_OPAMP || source == OTA {
        return save_install(root, bundled(source)?);
    }
    let directory = Path::new(source);
    if !directory.is_dir() {
        return Err(format!(
            "Skill source is neither a bundled name nor a directory: {source}"
        ));
    }
    let path = directory.join("SKILL.md");
    let markdown = fs::read_to_string(&path)
        .map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
    let skill = parse(markdown)?;
    let skill = match fs::read_to_string(directory.join("manifest.json")) {
        Ok(raw) => attach(skill, &raw)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => skill,
        Err(e) => return Err(storage_error(e)),
    };
    if skill.name == BASIC_OPAMP || skill.name == OTA {
        return Err(format!(
            "Skill name {} belongs to the bundled package.",
            skill.name
        ));
    }
    save_install(root, skill)
}

fn save_install(root: &Path, skill: Skill) -> Result<Value, String> {
    let result = entry(&skill, true);
    update(root, |installed| {
        installed.insert(skill.name.clone(), skill);
        Ok(result)
    })
}

pub(crate) fn remove_in(root: &Path, name: &str) -> Result<Value, String> {
    update(root, |installed| {
        let skill = installed
            .remove(name)
            .ok_or_else(|| format!("Skill is not installed: {name}"))?;
        Ok(entry(&skill, false))
    })
}

fn update(
    root: &Path,
    change: impl FnOnce(&mut Installed) -> Result<Value, String>,
) -> Result<Value, String> {
    let directory = root.join("skills");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&directory)
        .map_err(storage_error)?;
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(directory.join("update.lock"))
        .map_err(storage_error)?;
    lock.lock().map_err(storage_error)?;
    let mut skills = installed(root)?;
    let result = change(&mut skills)?;
    write_json(&directory.join("installed.json"), &skills)?;
    Ok(result)
}

pub(crate) fn installed(root: &Path) -> Result<Installed, String> {
    let mut installed: Installed =
        read_json(&root.join("skills/installed.json"))?.unwrap_or_default();
    if let Some(opamp) = installed.get_mut(BASIC_OPAMP) {
        *opamp = bundled(BASIC_OPAMP)?;
    }
    if let Some(ota) = installed.get_mut(OTA) {
        *ota = bundled(OTA)?;
    }
    Ok(installed)
}

fn storage_error(error: std::io::Error) -> String {
    format!("Skill storage error: {error}")
}

fn parse(markdown: String) -> Result<Skill, String> {
    let mut lines = markdown.split_inclusive('\n');
    if lines.next().map(str::trim_end) != Some("---") {
        return Err("SKILL.md must begin with YAML frontmatter.".into());
    }
    let mut header = String::new();
    loop {
        match lines.next() {
            Some(line) if line.trim_end() == "---" => break,
            Some(line) => header.push_str(line),
            None => return Err("SKILL.md has no closing frontmatter delimiter.".into()),
        }
    }
    let metadata: Metadata = yaml_serde::from_str(&header)
        .map_err(|error| format!("Invalid SKILL.md frontmatter: {error}"))?;
    let name = metadata.name;
    if name.is_empty()
        || name.len() > 64
        || name.starts_with('-')
        || name.ends_with('-')
        || name.contains("--")
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err("SKILL.md name must contain 1–64 lowercase letters, digits or single hyphens between name segments.".into());
    }
    if metadata.description.trim().is_empty() {
        return Err("SKILL.md description must not be empty.".into());
    }
    Ok(Skill {
        name,
        description: metadata.description,
        manifest: None,
        markdown,
    })
}

#[cfg(test)]
#[path = "skills_tests.rs"]
mod tests;
pub fn detail(id: &str) -> Result<Value, String> {
    let mut all = installed(&state_root()?)?;
    let installed = all.contains_key(id);
    let skill = match all.remove(id) {
        Some(s) => s,
        None => bundled(id)?,
    };
    let mut data = entry(&skill, installed);
    data["markdown"] = json!(skill.markdown);
    Ok(data)
}
#[test]
fn ota_discovery() {
    let s = bundled(OTA).unwrap();
    assert_eq!(s.name, OTA);
    assert!(s.markdown.contains("delegate_schematic_optimization"));
    assert_eq!(entry(&s, false)["pdk_support"][1], "smic55");
}
