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
            let policy = response.headers()["content-security-policy"]
                .to_str()
                .unwrap();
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

#[test]
fn public_bind_requires_token() {
    let output = Command::new(env!("CARGO_BIN_EXE_ic-agent"))
        .args(["web", "--bind", "0.0.0.0:0"])
        .env_remove("IC_AGENT_WEB_TOKEN_FILE")
        .env("IC_AGENT_WEB_TOKEN", "  ")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("non-loopback"));
}

#[test]
fn web_cookie_and_loopback_proxy() {
    use std::{
        io::{Read, Write},
        net::{TcpListener, TcpStream},
        time::Duration,
    };
    let root = std::env::temp_dir().join(format!("ic-gate-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let file = root.join("token");
    fs::write(&file, " test-secret\n").unwrap();
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_ic-agent"))
            .args(["web", "--bind", "localhost:0", "--auth-token-file"])
            .arg(file)
            .env("IC_AGENT_STATE_DIR", &root)
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
        root,
    );
    let line = BufReader::new(server.0.stderr.take().unwrap())
        .lines()
        .next()
        .unwrap()
        .unwrap();
    let base = line.split_whitespace().last().unwrap();
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();
    let get = |path: &str| client.get(format!("{base}{path}"));
    let login = |token: &str| {
        client
            .post(format!("{base}api/auth/login"))
            .json(&json!({"token":token}))
            .send()
            .unwrap()
    };
    assert_eq!(
        get("api/auth/status")
            .send()
            .unwrap()
            .json::<Value>()
            .unwrap(),
        json!({"authenticated":false,"auth_required":true})
    );
    assert_eq!(get("api/projects").send().unwrap().status(), 401);
    assert_eq!(get("novnc/6099/vnc.html").send().unwrap().status(), 401);
    assert_eq!(login("wrong").status(), 401);
    let res = login("test-secret");
    assert_eq!(res.status(), 200);
    let cookie = res.headers()["set-cookie"].to_str().unwrap();
    assert!(cookie.contains("HttpOnly"));
    let cookie = cookie.split(';').next().unwrap();
    let authed = |path: &str| get(path).header("Cookie", cookie);
    assert_eq!(authed("api/projects").send().unwrap().status(), 200);
    assert_eq!(authed("novnc/22/").send().unwrap().status(), 403);
    let mock = (6090..=6099)
        .rev()
        .find_map(|p| TcpListener::bind(("127.0.0.1", p)).ok())
        .unwrap();
    let port = mock.local_addr().unwrap().port();
    let worker = std::thread::spawn(move || {
        for ws in [false, true] {
            let (mut stream, _) = mock.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut lines = reader
                .by_ref()
                .lines()
                .map(Result::unwrap)
                .take_while(|s| !s.is_empty());
            assert_eq!(
                lines.next().unwrap(),
                if ws {
                    "GET /websockify HTTP/1.1"
                } else {
                    "GET /vnc.html?q=1 HTTP/1.1"
                }
            );
            assert!(!lines.any(|s| s.contains("secret") || s.contains("ic_agent_session")));
            if ws {
                stream.write_all(b"HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\r\n").unwrap();
                let mut buf = [0; 4];
                reader.read_exact(&mut buf).unwrap();
                assert_eq!(&buf, b"ping");
                stream.write_all(b"pong").unwrap();
            } else {
                stream
                    .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok")
                    .unwrap();
            }
        }
    });
    assert_eq!(
        get(&format!("novnc/{port}/vnc.html?q=1"))
            .bearer_auth("test-secret")
            .send()
            .unwrap()
            .text()
            .unwrap(),
        "ok"
    );
    let host = base.trim_start_matches("http://").trim_end_matches('/');
    let mut stream = TcpStream::connect(host).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    write!(stream,"GET /novnc/{port}/websockify HTTP/1.1\r\nHost: {host}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nCookie: {cookie}\r\n\r\nping").unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    assert!(reply.starts_with("HTTP/1.1 101") && reply.ends_with("pong"));
    worker.join().unwrap();
    let logout = client
        .post(format!("{base}api/auth/logout"))
        .header("Cookie", cookie)
        .send()
        .unwrap();
    assert!(logout.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .contains("Max-Age=0"));
    assert_eq!(authed("api/projects").send().unwrap().status(), 401);
}
