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
fn doctor_and_ledger() {
    let root = std::env::temp_dir().join(format!("ic-product-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_ic-agent"))
            .args(["web", "--bind", "127.0.0.1:0"])
            .env("IC_AGENT_WEB_TOKEN", "test-only")
            .env("IC_AGENT_API_KEY", "private-marker")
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
    let get = |path: &str| client.get(format!("{base}api/{path}"));
    let read = |path: &str| {
        get(path)
            .bearer_auth("test-only")
            .send()
            .unwrap()
            .error_for_status()
            .unwrap()
            .json::<Value>()
            .unwrap()
    };
    for path in ["doctor", "sessions/demo/ledger"] {
        assert_eq!(get(path).send().unwrap().status(), 401);
    }
    let d = read("doctor");
    assert!(!d.to_string().contains("private-marker"));
    assert_eq!(d["checks"].as_array().unwrap().len(), 5);
    for c in d["checks"].as_array().unwrap() {
        assert!(c["ok"].is_boolean());
        for k in ["id", "label", "detail", "hint"] {
            assert!(c[k].is_string());
        }
    }
    assert_eq!(d["checks"][4]["ok"], true);
    let path = "sessions/demo/ledger";
    assert_eq!(read(path)["steps"], json!([]));
    fs::write(root.join("ledgers/demo.json"),json!({"steps":[{"id":"1","title":"bias","status":"done"}],"candidates":[{"id":"a","label":"A","params":{},"metrics":{},"passed":true,"out_of_saturation":[]}]}).to_string()).unwrap();
    let l = read(path);
    assert_eq!(l["steps"][0]["title"], "bias");
    assert_eq!(l["comparison"]["ranked"][0]["label"], "A");
}
