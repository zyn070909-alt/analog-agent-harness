use crate::{
    projects::Project,
    runtime::{read_json, write_json},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    cell::RefCell,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
type Result<T> = std::result::Result<T, String>;
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
}
#[derive(Serialize, Deserialize)]
struct RunTrace {
    trace_id: String,
    project_id: Option<String>,
    session_id: String,
    started_at: u64,
    ended_at: u64,
    duration_ms: u64,
    error: Option<String>,
    status: String,
    model_steps: usize,
    spans: Vec<TraceSpan>,
}
#[derive(Serialize, Deserialize)]
struct TraceSpan {
    span_id: String,
    parent_span_id: Option<String>,
    kind: String,
    name: String,
    started_at: u64,
    duration_ms: u64,
    status: String,
    summary: String,
    error: Option<String>,
}
thread_local! {
static RUN:RefCell<Option<RunTrace>>=const{RefCell::new(None)};
static PROJECT:RefCell<Option<Project>>=const{RefCell::new(None)};
}
pub fn project() -> Option<Project> {
    PROJECT.with_borrow(Clone::clone)
}
pub fn run<T>(
    root: &Path,
    id: &str,
    p: Option<Project>,
    f: impl FnOnce() -> Result<T>,
) -> Result<T> {
    let dir = root.join("traces");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let start = now();
    let trace_id = format!("{start}-{}-{id}", std::process::id());
    RUN.set(Some(RunTrace {
        trace_id: trace_id.clone(),
        session_id: id.into(),
        project_id: p.as_ref().map(|x| x.id.clone()),
        started_at: start,
        ended_at: 0,
        duration_ms: 0,
        error: None,
        status: String::new(),
        model_steps: 0,
        spans: vec![],
    }));
    PROJECT.set(p);
    let result = f();
    PROJECT.set(None);

    let mut trace = RUN.take().unwrap();
    trace.error = result.as_ref().err().map(|e| e.chars().take(256).collect());
    trace.ended_at = now();
    trace.duration_ms = trace.ended_at.saturating_sub(start) / 1000000;
    trace.status = if result.is_ok() { "ok" } else { "error" }.into();
    write_json(&dir.join(format!("{trace_id}.json")), &trace)?;
    result
}
pub fn start(kind: &str, name: &str) -> String {
    let id = now().to_string();
    RUN.with_borrow_mut(|r| {
        if let Some(t) = r {
            if kind == "model_step" {
                t.model_steps += 1
            }
            let parent = t
                .spans
                .iter()
                .rev()
                .find(|s| s.status == "running" || (kind != "model_step" && s.kind == "model_step"))
                .map(|s| s.span_id.clone());
            t.spans.push(TraceSpan {
                span_id: id.clone(),
                parent_span_id: parent,
                kind: kind.into(),
                name: name.into(),
                started_at: now(),
                duration_ms: 0,
                status: "running".into(),
                summary: String::new(),
                error: None,
            })
        }
    });
    id
}
pub fn current() -> Value {
    RUN.with_borrow(|r| json!(r.as_ref().and_then(|t| t.spans.last()).map(|s| &s.span_id)))
}
pub fn finish(id: &str, status: &str) {
    finish_with_error(id, status, None)
}
pub fn finish_with_error(id: &str, status: &str, error: Option<&str>) {
    RUN.with_borrow_mut(|r| {
        if let Some(s) = r
            .as_mut()
            .and_then(|t| t.spans.iter_mut().rev().find(|s| s.span_id == id))
        {
            s.duration_ms = now().saturating_sub(s.started_at) / 1000000;
            s.status = status.into();
            s.summary = format!("{} {status}", s.name);
            if status != "ok" {
                s.error = Some(error.unwrap_or(&s.summary).chars().take(256).collect())
            }
        }
    })
}
pub fn get(root: &Path, id: Option<&str>, project: Option<&str>) -> Result<Value> {
    let dir = root.join("traces");
    if let Some(id) = id {
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
            return Err("Invalid trace ID".into());
        }
        return read_json(&dir.join(format!("{id}.json")))?.ok_or("Unknown trace".into());
    }
    if !dir.exists() {
        return Ok(json!([]));
    }
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    let mut out = vec![];
    for file in files.iter().rev() {
        if let Some(mut t) = read_json::<Value>(file)? {
            if project.is_none() || project == t["project_id"].as_str() {
                t.as_object_mut().ok_or("Invalid trace")?.remove("spans");
                out.push(t);
                if out.len() == 100 {
                    break;
                }
            }
        }
    }
    Ok(json!(out))
}
#[test]
fn roundtrip() {
    let root = std::env::temp_dir().join(now().to_string());
    run(&root, "1", None, || {
        let m = start("model_step", "model");
        finish(&m, "ok");
        let s = start("subagent", "size");
        finish(&s, "error");
        Ok(())
    })
    .unwrap();
    let list = get(&root, None, None).unwrap();
    let t = get(&root, list[0]["trace_id"].as_str(), None).unwrap();
    assert_eq!(t["model_steps"], 1);
    assert_eq!(t["spans"][1]["parent_span_id"], t["spans"][0]["span_id"]);
    assert!(get(&root, Some("../"), None).is_err());
    std::fs::remove_dir_all(root).unwrap();
}
