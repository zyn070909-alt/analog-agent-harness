use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Child, Command, Stdio},
};
struct Server(Child, PathBuf);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
        let _ = fs::remove_dir_all(&self.1);
    }
}
#[test]
fn web_project_binding_catalog_and_traces() {
    let root = std::env::temp_dir().join(format!("ic-wave1-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_ic-agent"))
            .args(["web", "--bind", "127.0.0.1:0"])
            .env_remove("IC_AGENT_WEB_TOKEN")
            .env("IC_AGENT_STATE_DIR", &root)
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
        root.clone(),
    );
    let line = BufReader::new(server.0.stderr.take().unwrap())
        .lines()
        .next()
        .unwrap()
        .unwrap();
    let base = line.split_whitespace().last().unwrap();
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .build()
        .unwrap();
    let api = |method: &str, path: &str, data: Value| -> Value {
        let response = client
            .request(method.parse().unwrap(), format!("{base}api/{path}"))
            .json(&data)
            .send()
            .unwrap()
            .error_for_status()
            .unwrap();
        response.json().unwrap()
    };
    let mut sessions = vec![];
    for name in ["a", "b"] {
        let path = root.join(name);
        fs::create_dir(&path).unwrap();
        let p = api(
            "POST",
            "projects",
            json!({"name":name,"workspace_root":path,"pdk_kind":"smic55","bridge_url":"tcp://localhost:12345","pdk_config_path":"models.json","novnc_url":"https://desktop.example.test/vnc.html?private=1"}),
        );
        let id = p["id"].as_str().unwrap();
        let opened = api("POST", &format!("projects/{id}/open"), json!({}));
        assert_eq!(opened["bridge"]["port"], 12345);
        assert_eq!(opened["pdk"]["path"], json!(path.join("models.json")));
        let session = api("POST", "sessions", json!({}));
        sessions.push((
            session["id"].as_str().unwrap().to_owned(),
            path,
            id.to_owned(),
        ));
    }
    for (path, marker) in [
        ("", "show-traces"),
        ("workbench.js", "renderProjects"),
        ("workbench.css", ".project-row"),
    ] {
        let response = client.get(format!("{base}{path}")).send().unwrap();
        assert_eq!(response.status(), 200);
        if path.is_empty() {
            let policy = response.headers()["content-security-policy"].to_str().unwrap();
            assert!(policy.contains("https://desktop.example.test"));
            assert!(!policy.contains("private=1"));
        }
        assert!(response.text().unwrap().contains(marker));
    }
    for (session, path, id) in sessions {
        let history = api("GET", &format!("sessions/{session}"), Value::Null);
        assert_eq!(history["project"], json!(path));
        assert_eq!(history["binding"]["id"], id);
        api("DELETE", &format!("projects/{id}"), Value::Null);
        assert!(path.is_dir());
    }
    assert_eq!(api("GET", "projects", Value::Null)["projects"], json!([]));
    api("POST", "skills/install", json!({"id":"ota-5t-sim"}));
    assert_eq!(
        api("GET", "skills/ota-5t-sim", Value::Null)["installed"],
        true
    );
    fs::create_dir(root.join("traces")).unwrap();
    fs::write(
        root.join("traces/1.json"),
        r#"{"trace_id":"1","project_id":"a","spans":[]}"#,
    )
    .unwrap();
    assert_eq!(api("GET", "traces?project_id=b", Value::Null), json!([]));
    assert_eq!(api("GET", "traces/1", Value::Null)["spans"], json!([]));
}
