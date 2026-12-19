use crate::runtime::{read_json, state_root, write_json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{path::Path, sync::Mutex};
type Result<T> = std::result::Result<T, String>;
static LOCK: Mutex<()> = Mutex::new(());
#[derive(Clone, Serialize, Deserialize)]
pub struct Project {
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub workspace_root: String,
    pub pdk_kind: String,
    pub pdk_config_path: Option<String>,
    pub bridge_url: Option<String>,
    pub novnc_url: Option<String>,
    #[serde(default)]
    created_at: u64,
    #[serde(default)]
    updated_at: u64,
}
impl Project {
    pub fn port(&self) -> Option<u16> {
        reqwest::Url::parse(self.bridge_url.as_ref()?)
            .ok()?
            .port_or_known_default()
    }
    pub fn probe_bridge(&self) -> Value {
        let port = self.port();
        let result = port.map(|port| {
            std::net::TcpStream::connect_timeout(
                &([127, 0, 0, 1], port).into(),
                std::time::Duration::from_secs(2),
            )
        });
        json!({
            "configured": self.bridge_url.is_some(),
            "port": port,
            "reachable": matches!(result, Some(Ok(_))),
            "error": result.and_then(|r| r.err()).map(|e| e.to_string())
        })
    }
    pub fn config(&self) -> std::path::PathBuf {
        Path::new(&self.workspace_root).join(
            self.pdk_config_path
                .as_deref()
                .unwrap_or("ic_agent_pdk.json"),
        )
    }
}
#[derive(Default, Serialize, Deserialize)]
pub struct ProjectRegistry {
    pub(crate) projects: Vec<Project>,
    active_project: Option<String>,
}
pub fn access<T>(write: bool, f: impl FnOnce(&mut ProjectRegistry) -> Result<T>) -> Result<T> {
    let _guard = LOCK.lock().map_err(|e| e.to_string())?;
    let root = state_root()?;
    let path = root.join("projects.json");
    let mut registry = read_json(&path)?.unwrap_or_default();
    let result = f(&mut registry)?;
    if write {
        std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
        write_json(&path, &registry)?;
    }
    Ok(result)
}
impl ProjectRegistry {
    pub fn active(&self) -> Option<Project> {
        self.projects
            .iter()
            .find(|p| Some(&p.id) == self.active_project.as_ref())
            .cloned()
    }
    pub fn register(&mut self, input: Value, remote: bool) -> Result<Value> {
        let mut p: Project = serde_json::from_value(input).map_err(|e| e.to_string())?;
        if p.name.trim().is_empty()
            || p.workspace_root.is_empty()
            || !matches!(p.pdk_kind.as_str(), "smic110" | "smic55" | "custom")
        {
            return Err("Invalid project name, root or PDK".into());
        }
        if !remote {
            let root = Path::new(&p.workspace_root)
                .canonicalize()
                .map_err(|e| e.to_string())?;
            if !root.is_dir() {
                return Err("Expected directory".into());
            }
            p.workspace_root = root.display().to_string();
        }
        if let Some(url) = &p.bridge_url {
            let u = reqwest::Url::parse(url).map_err(|e| e.to_string())?;
            if !matches!(u.host_str(), Some("localhost" | "127.0.0.1"))
                || !matches!(u.scheme(), "http" | "tcp")
                || p.port().unwrap_or(0) == 0
            {
                return Err("Use a loopback Bridge URL with port".into());
            }
        }
        let now = crate::tracing_store::now();
        p.id = now.to_string();
        p.created_at = now;
        p.updated_at = now;
        if let Some(existing) = self
            .projects
            .iter()
            .find(|x| x.workspace_root == p.workspace_root)
        {
            return Ok(json!(existing));
        }
        self.projects.push(p.clone());
        Ok(json!(p))
    }
    pub fn change(&mut self, id: &str, open: bool) -> Result<Value> {
        let i = self
            .projects
            .iter()
            .position(|p| p.id == id)
            .ok_or("Unknown project")?;
        if !open {
            self.projects.remove(i);
            if self.active_project.as_deref() == Some(id) {
                self.active_project = None
            }
            return Ok(json!({"removed":id}));
        }
        let p = &mut self.projects[i];
        p.updated_at = crate::tracing_store::now();
        self.active_project = Some(id.into());
        Ok(
            json!({"project":p,"pdk":{"path":p.config(),"exists":p.config().is_file()}}),
        )
    }
}
#[test]
fn switch_and_unregister() {
    let mut r = ProjectRegistry::default();
    let mut ids = vec![];
    for path in [".", "src"] {
        let p = r
            .register(
                json!({"name":"test","workspace_root":path,"pdk_kind":"smic55"}),
                false,
            )
            .unwrap();
        let id = p["id"].as_str().unwrap();
        r.change(id, true).unwrap();
        ids.push(id.to_string());
        assert_eq!(r.active().unwrap().workspace_root, p["workspace_root"]);
    }
    assert_ne!(ids[0], ids[1]);
    r.change(&ids[1], false).unwrap();
    assert!(r.active().is_none());
    assert!(Path::new("src").is_dir());
}

#[test]
fn bridge_reachability() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let mut p: Project = serde_json::from_value(json!({
        "name":"test", "workspace_root":".", "pdk_kind":"custom"
    })).unwrap();
    assert_eq!(p.probe_bridge()["configured"], false);
    p.bridge_url = Some(format!("tcp://{addr}"));
    assert_eq!(p.probe_bridge(), json!({
        "configured":true, "reachable":true, "port":addr.port(), "error":null
    }));
    drop(listener);
    let status = p.probe_bridge();
    assert_eq!(status["reachable"], false);
    assert!(status["error"].is_string());
}
