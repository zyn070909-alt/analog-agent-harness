use super::*;
use std::io::{BufRead, BufReader, Read};
use std::net::{TcpListener, TcpStream};
use std::thread;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path =
            env::temp_dir().join(format!("ic-agent-runtime-test-{}", timestamp().as_nanos()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn tool_call(id: &str, name: &str, args: Value) -> Value {
    json!({
        "id": id, "type": "function",
        "function": { "name": name, "arguments": args.to_string() }
    })
}

fn reply(content: &str) -> Value {
    json!({"role": "assistant", "content": content})
}

fn read_model_request(stream: &mut TcpStream) -> Value {
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    assert_eq!(line.trim(), "POST /v1/chat/completions HTTP/1.1");
    let mut length = None;
    let mut authorized = false;
    loop {
        line.clear();
        assert_ne!(reader.read_line(&mut line).unwrap(), 0);
        if line == "\r\n" {
            break;
        }
        let (key, value) = line.trim().split_once(':').unwrap();
        match key.to_ascii_lowercase().as_str() {
            "content-length" => length = Some(value.trim().parse().unwrap()),
            "authorization" => authorized = value.trim() == "Bearer fixture-model-secret",
            _ => {}
        }
    }
    assert!(authorized);
    let mut body = vec![0; length.unwrap()];
    reader.read_exact(&mut body).unwrap();
    let request: Value = serde_json::from_slice(&body).unwrap();
    assert!(!request.to_string().contains("fixture-model-secret"));
    request
}

fn exchange(mut stream: TcpStream, message: Value) -> Value {
    let request = read_model_request(&mut stream);
    let response = json!({"choices": [{"message": message}]}).to_string();
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        response.len(),
        response
    ).unwrap();
    request
}

#[test]
fn model_retries_transient_failures_and_recovers() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let (mut disconnected, _) = listener.accept().unwrap();
        let request = read_model_request(&mut disconnected);
        drop(disconnected);

        let (mut unavailable, _) = listener.accept().unwrap();
        assert_eq!(read_model_request(&mut unavailable), request);
        unavailable
            .write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .unwrap();
        drop(unavailable);

        let (mut truncated, _) = listener.accept().unwrap();
        assert_eq!(read_model_request(&mut truncated), request);
        truncated
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\n{")
            .unwrap();
        drop(truncated);

        assert_eq!(
            exchange(listener.accept().unwrap().0, reply("Recovered.")),
            request
        );
    });
    let model = Model::new(&base, "local-fake".into(), "fixture-model-secret".into()).unwrap();
    assert_eq!(model.complete(vec![], false).unwrap(), reply("Recovered."));
    server.join().unwrap();
}

#[test]
fn model_returns_auth_failure_without_retry() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let (mut unauthorized, _) = listener.accept().unwrap();
        read_model_request(&mut unauthorized);
        unauthorized
            .write_all(b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .unwrap();
        listener
    });
    let model = Model::new(&base, "local-fake".into(), "fixture-model-secret".into()).unwrap();
    assert_eq!(
        model.complete(vec![], false).unwrap_err(),
        "Model request returned HTTP 401."
    );
    let listener = server.join().unwrap();
    listener.set_nonblocking(true).unwrap();
    assert_eq!(listener.accept().unwrap_err().kind(), ErrorKind::WouldBlock);
}

#[test]
fn model_executes_tools_and_resumes_from_a_fresh_runtime() {
    let fixture = Fixture::new();
    let project = fixture.0.join("project");
    fs::create_dir(&project).unwrap();
    fs::write(project.join("cds.lib"), "DEFINE example ./example\n").unwrap();
    let id = create_in(&fixture.0, None, Some(project.to_str().unwrap().into())).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let first = exchange(
            listener.accept().unwrap().0,
            json!({
                "role": "assistant", "content": null,
                "tool_calls": [
                    tool_call("sniff-1", "sniff", json!({})),
                    tool_call("override-1", "sniff", json!({"ssh": "other"}))
                ]
            }),
        );
        assert_eq!(first["messages"][1]["content"], "只读探测现场");
        let second = exchange(
            listener.accept().unwrap().0,
            reply("探测完成 fixture-model-secret"),
        );
        assert_eq!(second["messages"][3]["tool_call_id"], "sniff-1");
        let receipt: Value =
            serde_json::from_str(second["messages"][3]["content"].as_str().unwrap()).unwrap();
        assert_eq!(receipt["sequence"], 1);
        assert_eq!(
            receipt["detail"]["receipt"]["result"]["project"]["cds_lib"]["ok"],
            true
        );
        let denied: Value =
            serde_json::from_str(second["messages"][4]["content"].as_str().unwrap()).unwrap();
        assert_eq!(denied["status"], "error");
        let third = exchange(
            listener.accept().unwrap().0,
            reply("上一轮的探测证据仍可用"),
        );
        assert_eq!(third["messages"][3]["tool_call_id"], "sniff-1");
        assert_eq!(third["messages"][5]["content"], "探测完成 [REDACTED]");
        assert_eq!(third["messages"][6]["content"], "继续解释上一轮");
    });

    let model = || Model::new(&base, "local-fake".into(), "fixture-model-secret".into()).unwrap();
    assert_eq!(
        run_turn(&directory, "只读探测现场", &model()).unwrap(),
        "探测完成 [REDACTED]"
    );
    assert_eq!(
        run_turn(&directory, "继续解释上一轮", &model()).unwrap(),
        "上一轮的探测证据仍可用"
    );
    server.join().unwrap();
    let session = load(&directory).unwrap();
    let traces = crate::tracing_store::get(&fixture.0, None, None).unwrap();
    assert_eq!(traces.as_array().unwrap().len(), 2);
    let first = crate::tracing_store::get(&fixture.0, traces[1]["trace_id"].as_str(), None).unwrap();
    assert_eq!(first["model_steps"], 2);
    assert_eq!(first["spans"][2]["status"], "error");
    assert_eq!(session.tool_observations.len(), 2);
    assert_eq!(
        session.user_instructions,
        ["只读探测现场", "继续解释上一轮"]
    );
    assert_eq!(session.status, "complete");
    assert!(!fs::read_to_string(directory.join("session.json"))
        .unwrap()
        .contains("fixture-model-secret"));
}

#[test]
fn resume_continues_original_turn_without_replaying_a_started_call() {
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, None).unwrap();
    let directory = fixture.0.join(id);
    let mut session = load(&directory).unwrap();
    session.status = "running".into();
    session.user_instructions.push("Inspect the workspace".into());
    session.messages.push(json!({"role": "user", "content": "Inspect the workspace"}));
    session.messages.push(json!({
        "role": "assistant", "content": null,
        "tool_calls": [
            tool_call("unknown", "sniff", json!({})),
            tool_call("unstarted", "read_observation", json!({"sequence": 1}))
        ]
    }));
    session.pending = Some(Pending { message: 1, next: 0, started: true });
    save(&directory, &mut session).unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let request = exchange(listener.accept().unwrap().0, reply("Inspection resumed"));
        let messages = request["messages"].as_array().unwrap();
        assert_eq!(messages.iter().filter(|message| message["role"] == "user").count(), 1);
        assert_eq!(messages[messages.len() - 2]["tool_call_id"], "unknown");
        assert_eq!(messages[messages.len() - 1]["tool_call_id"], "unstarted");
    });
    let model = Model::new(&base, "fixture".into(), "fixture-model-secret".into()).unwrap();
    assert_eq!(resume_turn(&directory, &model).unwrap(), "Inspection resumed");
    server.join().unwrap();

    let session = load(&directory).unwrap();
    assert_eq!(session.status, "complete");
    assert_eq!(session.tool_observations[0].status, "interrupted");
    assert_eq!(session.tool_observations[1].status, "ok");
    assert!(resume_turn(&directory, &model).is_err());
}

#[test]
fn recovery_indexes_existing_receipt_and_marks_unknown_completion() {
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, None).unwrap();
    let directory = fixture.0.join(id);
    let model = Model::new("http://localhost/v1", "unused".into(), String::new()).unwrap();
    let mut session = load(&directory).unwrap();
    session.messages.push(json!({
        "role": "assistant", "content": null,
        "tool_calls": [
            tool_call("finished", "sniff", json!({})),
            tool_call("unknown", "sniff", json!({})),
            tool_call("not-started", "sniff", json!({}))
        ]
    }));
    session.pending = Some(Pending {
        message: 0,
        next: 0,
        started: true,
    });
    save(&directory, &mut session).unwrap();
    let result = json!({"status": "ok", "result": {"marker": "saved receipt"}});
    write_json(&directory.join("observation-000001.json"), &result).unwrap();
    assert!(load_observation(&directory, &load(&directory).unwrap(), 1).is_err());

    let mut session = load(&directory).unwrap();
    process_tool(&directory, &mut session, &model, true).unwrap();
    session.pending.as_mut().unwrap().started = true;
    save(&directory, &mut session).unwrap();
    let mut session = load(&directory).unwrap();
    while session.pending.is_some() {
        process_tool(&directory, &mut session, &model, true).unwrap();
    }
    let session = load(&directory).unwrap();
    assert!(session.pending.is_none());
    assert_eq!(session.tool_observations.len(), 3);
    assert_eq!(session.tool_observations[0].call_id, "finished");
    assert_eq!(session.tool_observations[0].status, "ok");
    assert_eq!(session.tool_observations[1].status, "interrupted");
    assert!(session.messages[2]["content"]
        .as_str()
        .unwrap()
        .contains("completion is unknown"));
    assert!(session.messages[3]["content"]
        .as_str()
        .unwrap()
        .contains("did not begin"));
    assert_eq!(
        read_json::<Value>(&directory.join("observation-000001.json")).unwrap(),
        Some(result.clone())
    );
    assert_eq!(load_observation(&directory, &session, 1).unwrap(), result);
    assert!(load_observation(&directory, &session, 0).is_err());
    assert!(load_observation(&directory, &session, 4).is_err());
    let evidence = execute(
        &directory,
        &session,
        &tool_call("retrieve", "read_observation", json!({"sequence": 1})),
    );
    assert!(evidence["result"]["page"]
        .as_str()
        .unwrap()
        .contains("saved receipt"));
}

#[test]
fn compaction_keeps_user_constraints_and_tool_groups_and_turn_lock_is_exclusive() {
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, None).unwrap();
    let directory = fixture.0.join(id);
    let held = lock(&directory).unwrap();
    assert!(lock(&directory).unwrap_err().contains("in progress"));
    // A parallel test can fork while this file is open. Release the lock
    // explicitly so an inherited descriptor cannot extend this assertion's hold.
    held.unlock().unwrap();
    drop(held);
    assert!(lock(&directory).is_ok());

    let mut session = load(&directory).unwrap();
    session.user_instructions.push("禁止修改原始 OA".into());
    session
        .messages
        .push(json!({"role": "user", "content": "禁止修改原始 OA"}));
    for index in 0..12 {
        session.messages.push(json!({
            "role": "assistant", "content": null,
            "tool_calls": [tool_call(&index.to_string(), "sniff", json!({}))]
        }));
        session.messages.push(json!({
            "role": "tool", "tool_call_id": index.to_string(), "content": "a".repeat(6000)
        }));
        session.tool_observations.push(Observation {
            call_id: index.to_string(),
            tool: "sniff".into(),
            evidence: "test".into(),
            status: "ok".into(),
        });
    }
    let messages = context(&session, &skills::Installed::new(), "", DEFAULT_CONTEXT_BYTES);
    assert!(messages[0]["content"]
        .as_str()
        .unwrap()
        .contains("earlier_evidence_count"));
    assert_eq!(messages[1]["content"], "禁止修改原始 OA");
    for pair in messages[2..].chunks_exact(2) {
        assert_eq!(pair[0]["tool_calls"][0]["id"], pair[1]["tool_call_id"]);
    }
    let expanded = context(&session, &skills::Installed::new(), "", 200_000);
    assert_eq!(&expanded[1..], session.messages);
}

#[test]
fn default_model_step_budget_is_45() {
    assert_eq!(
        turn_budget("STEPS", Err(env::VarError::NotPresent), DEFAULT_MODEL_STEPS, 96).unwrap(),
        45
    );
}

#[test]
fn model_turn_budgets_accept_bounded_overrides() {
    assert_eq!(
        turn_budget("STEPS", Ok("48".into()), DEFAULT_MODEL_STEPS, 96).unwrap(),
        48
    );
    for invalid in ["0", "97", "1.5", ""] {
        assert_eq!(
            turn_budget("STEPS", Ok(invalid.into()), DEFAULT_MODEL_STEPS, 96).unwrap_err(),
            "STEPS must be an integer between 1 and 96."
        );
    }
}

#[test]
fn skill_installation_changes_model_context_and_tool_access_in_the_same_session() {
    let fixture = Fixture::new();
    let id = create_in(
        &fixture.0,
        Some("bound-host"),
        Some("/bound-project".into()),
    )
    .unwrap();
    let directory = fixture.0.join(id);
    let source = fixture.0.join("local-guide");
    fs::create_dir(&source).unwrap();
    fs::write(
        source.join("SKILL.md"),
        "---\nname: local-guide\ndescription: Fixture guidance\n---\nFollow the guide fixture-model-secret.",
    )
    .unwrap();
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let model = Model::new(&base, "local-fake".into(), "fixture-model-secret".into()).unwrap();
    let server = thread::spawn(move || {
        for installed in [false, true, false] {
            let request = exchange(listener.accept().unwrap().0, reply("done"));
            let context = request["messages"][0]["content"].as_str().unwrap();
            assert!(context.contains("bound-host"));
            assert!(context.contains("/bound-project"));
            assert_eq!(context.contains("Installed skill basic-opamp"), installed);
            assert_eq!(context.contains("Follow the guide [REDACTED]."), installed);
            let tools = request["tools"].as_array().unwrap();
            for name in ["design_opamp", "size_opamp"] {
                assert_eq!(
                    tools.iter().any(|tool| tool["function"]["name"] == name),
                    installed
                );
            }
        }
    });

    let call = tool_call("design", "design_opamp", json!({}));
    let session = load(&directory).unwrap();
    assert!(execute(&directory, &session, &call)["error"]
        .as_str()
        .unwrap()
        .contains("Install basic-opamp"));
    run_turn(&directory, "Before installation", &model).unwrap();

    skills::install_in(&fixture.0, BASIC_OPAMP).unwrap();
    skills::install_in(&fixture.0, source.to_str().unwrap()).unwrap();
    let override_call = tool_call("override", "design_opamp", json!({"ssh": "other"}));
    assert!(execute(&directory, &session, &override_call)["error"]
        .as_str()
        .unwrap()
        .contains("schema"));
    let missing_project = create_in(&fixture.0, Some("bound-host"), None).unwrap();
    let missing_project = fixture.0.join(missing_project);
    let remote_session = load(&missing_project).unwrap();
    let dispatched = execute(&missing_project, &remote_session, &call);
    assert_eq!(dispatched["status"], "error");
    assert!(dispatched["error"]
        .as_str()
        .unwrap()
        .contains("bound project"));
    run_turn(&directory, "With skills installed", &model).unwrap();

    skills::remove_in(&fixture.0, BASIC_OPAMP).unwrap();
    skills::remove_in(&fixture.0, "local-guide").unwrap();
    assert!(execute(&directory, &session, &call)["error"]
        .as_str()
        .unwrap()
        .contains("Install basic-opamp"));
    run_turn(&directory, "After uninstall", &model).unwrap();
    server.join().unwrap();
}

fn sizing_args() -> Value {
    json!({
        "constraints": {
            "min_gain_db": 38,
            "min_ugf_hz": 45_000_000,
            "max_idd_a": 0.000085,
            "min_vout_v": 0.5,
            "max_vout_v": 0.8
        }
    })
}

#[test]
fn sizing_requires_installed_skill_and_valid_arguments() {
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, Some("bound-host"), None).unwrap();
    let directory = fixture.0.join(id);
    let session = load(&directory).unwrap();
    let dispatch = |args| execute(&directory, &session, &tool_call("size", "size_opamp", args));

    let args = sizing_args();
    assert_eq!(
        dispatch(args.clone())["error"],
        "Install basic-opamp to use size_opamp."
    );
    skills::install_in(&fixture.0, BASIC_OPAMP).unwrap();

    let defaults: SizeOpampArgs = parse_args(&args.to_string()).unwrap();
    assert!(!defaults.native_oa);
    assert_eq!(defaults.max_trials, 12);
    assert_eq!(defaults.constraints.max_idd_a, 0.000085);

    for max_trials in [0, 33] {
        let mut invalid = args.clone();
        invalid["max_trials"] = json!(max_trials);
        assert_eq!(
            dispatch(invalid)["error"],
            "max_trials must be between 1 and 32."
        );
    }
    let mut missing_limit = args.clone();
    missing_limit["constraints"]
        .as_object_mut()
        .unwrap()
        .remove("min_gain_db");
    let mut host_override = args.clone();
    host_override["ssh"] = json!("other");
    let mut extra_limit = args;
    extra_limit["constraints"]["corner"] = json!("ff");
    for invalid in [json!({}), missing_limit, host_override, extra_limit] {
        assert_eq!(
            dispatch(invalid)["error"],
            "Tool arguments do not match its schema."
        );
    }
}

#[test]
fn one_sizing_call_records_a_bound_project_failure() {
    let fixture = Fixture::new();
    skills::install_in(&fixture.0, BASIC_OPAMP).unwrap();
    let id = create_in(&fixture.0, Some("bound-host"), None).unwrap();
    let directory = fixture.0.join(id);
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let prompt = "按增益至少 38 dB、UGF 至少 45 MHz、电流至多 85 µA、输出 0.5–0.8 V 做 sizing，并从 OA 重新网表化复验";
    let server = thread::spawn(move || {
        let mut args = sizing_args();
        args["native_oa"] = json!(true);
        args["max_trials"] = json!(1);
        let request = exchange(
            listener.accept().unwrap().0,
            json!({
                "role": "assistant", "content": null,
                "tool_calls": [tool_call("sizing", "size_opamp", args)]
            }),
        );
        assert_eq!(request["messages"][1]["content"], prompt);
        let continued = exchange(
            listener.accept().unwrap().0,
            reply("缺少绑定工程，回执 1。"),
        );
        let observation: Value =
            serde_json::from_str(continued["messages"][3]["content"].as_str().unwrap()).unwrap();
        assert_eq!(observation["status"], "error");
        assert_eq!(observation["sequence"], 1);
        assert!(observation["detail"]["receipt"]["error"]
            .as_str()
            .unwrap()
            .contains("project"));
    });
    let model = Model::new(&base, "local-fake".into(), "fixture-model-secret".into()).unwrap();
    assert_eq!(
        run_turn(&directory, prompt, &model).unwrap(),
        "缺少绑定工程，回执 1。"
    );
    server.join().unwrap();
    let session = load(&directory).unwrap();
    assert_eq!(session.tool_observations.len(), 1);
    assert_eq!(session.tool_observations[0].tool, "size_opamp");
    assert_eq!(
        load_observation(&directory, &session, 1).unwrap()["status"],
        "error"
    );
}

#[test]
fn long_sizing_receipt_exposes_native_failure_and_preserves_candidate_evidence() {
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, None).unwrap();
    let directory = fixture.0.join(id);
    let model = Model::new("http://localhost/v1", "unused".into(), String::new()).unwrap();
    let mut session = load(&directory).unwrap();
    let mut args = sizing_args();
    args["native_oa"] = json!(true);
    session.messages.push(json!({
        "role": "assistant", "tool_calls": [tool_call("sizing", "size_opamp", args)]
    }));
    session.pending = Some(Pending {
        message: session.messages.len() - 1,
        next: 0,
        started: true,
    });
    let receipt = json!({
        "status": "error",
        "result": {
            "ok": false,
            "criteria_met": false,
            "termination": "native_oa_failed",
            "selected_trial": 4,
            "measurements": {"ac": {"gain_at_start_db": 39.0}},
            "candidates": [{"detail": "尺寸".repeat(2_000)}],
            "native_oa": {
                "ok": false,
                "criteria_met": false,
                "stage": "native_spectre",
                "measurements": {"ac": {"gain_at_start_db": 37.0}}
            }
        }
    });
    write_json(&directory.join("observation-000001.json"), &receipt).unwrap();
    process_tool(&directory, &mut session, &model, true).unwrap();

    let message = session.messages.last().unwrap();
    let observation: Value = serde_json::from_str(message["content"].as_str().unwrap()).unwrap();
    assert_eq!(observation["sequence"], 1);
    assert_eq!(observation["status"], "error");
    assert_eq!(observation["detail"]["truncated"], true);
    let summary = &observation["detail"]["summary"];
    assert_eq!(
        summary["sizing_measurements"]["ac"]["gain_at_start_db"],
        39.0
    );
    assert_eq!(summary["native_oa"]["stage"], "native_spectre");
    assert_eq!(
        summary["native_oa"]["measurements"]["ac"]["gain_at_start_db"],
        37.0
    );
    assert_eq!(load_observation(&directory, &session, 1).unwrap(), receipt);
}

#[test]
fn model_reads_a_project_file_and_runs_a_shell_command_in_one_turn() {
    let fixture = Fixture::new();
    let project = fixture.0.join("workspace");
    fs::create_dir(&project).unwrap();
    fs::write(project.join("cds.lib"), "DEFINE mock ./mock\n").unwrap();
    let id = create_in(&fixture.0, None, Some(project.to_str().unwrap().into())).unwrap();
    let directory = fixture.0.join(id);
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let request = exchange(
            listener.accept().unwrap().0,
            json!({
                "role": "assistant", "content": null,
                "tool_calls": [
                    tool_call("read-workspace", "read_file", json!({"path": "cds.lib"})),
                    tool_call("shell-workspace", "run_shell", json!({"command": "printf 'mock simulator 1.0\\n'"})),
                ]
            }),
        );
        let tools = request["tools"].as_array().unwrap();
        for name in [
            "list_dir",
            "read_file",
            "write_file",
            "search_files",
            "run_shell",
        ] {
            let definition = tools
                .iter()
                .find(|tool| tool["function"]["name"] == name)
                .unwrap();
            assert_eq!(
                definition["function"]["parameters"]["additionalProperties"],
                false
            );
        }
        let request = exchange(
            listener.accept().unwrap().0,
            reply("Read mock and verified simulator 1.0."),
        );
        let tool_result = |index: usize| -> Value {
            serde_json::from_str(request["messages"][index]["content"].as_str().unwrap()).unwrap()
        };
        assert_eq!(
            tool_result(3)["detail"]["receipt"]["result"]["lines"][0],
            json!({"line": 1, "text": "DEFINE mock ./mock"})
        );
        assert_eq!(
            tool_result(4)["detail"]["receipt"]["result"]["stdout"],
            "mock simulator 1.0\n"
        );
        assert_eq!(
            tool_result(4)["detail"]["receipt"]["result"]["exit_code"],
            0
        );
    });
    let model = Model::new(&base, "local-fake".into(), "fixture-model-secret".into()).unwrap();
    let reply = run_turn(
        &directory,
        "Read cds.lib and check the simulator version.",
        &model,
    )
    .unwrap();
    assert_eq!(reply, "Read mock and verified simulator 1.0.");
    server.join().unwrap();
    let session = load(&directory).unwrap();
    assert_eq!(session.tool_observations.len(), 2);
    assert_eq!(session.tool_observations[0].tool, "read_file");
    assert_eq!(session.tool_observations[1].tool, "run_shell");
    for sequence in 1..=2 {
        assert_eq!(
            load_observation(&directory, &session, sequence).unwrap()["status"],
            "ok"
        );
    }
}

#[test]
fn workspace_dispatch_rejects_remote_unbound_and_unknown_arguments() {
    let fixture = Fixture::new();
    for ssh in [None, Some("remote.example")] {
        let id = create_in(&fixture.0, ssh, None).unwrap();
        let directory = fixture.0.join(id);
        let session = load(&directory).unwrap();
        for (name, mut args) in [
            ("list_dir", json!({})),
            ("read_file", json!({"path": "cds.lib"})),
            ("write_file", json!({"path": "new", "content": ""})),
            ("search_files", json!({"query": "test"})),
            ("run_shell", json!({"command": "exit 0"})),
        ] {
            let error = execute(&directory, &session, &tool_call("test", name, args.clone()));
            let expected = if ssh.is_some() {
                "only for local"
            } else {
                "bound local project"
            };
            assert!(error["error"].as_str().unwrap().contains(expected));
            args["unknown"] = json!(true);
            let error = execute(&directory, &session, &tool_call("test", name, args));
            assert!(error["error"].as_str().unwrap().contains("schema"));
        }
    }
}

#[test]
fn model_calls_eval_skill_and_receives_validated_observations() {
    let fixture = Fixture::new();
    let project = fixture.0.join("project");
    fs::create_dir(&project).unwrap();
    fs::write(project.join("cds.lib"), "").unwrap();
    let id = create_in(&fixture.0, None, Some(project.to_str().unwrap().into())).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let request = exchange(
            listener.accept().unwrap().0,
            json!({
                "role": "assistant", "content": null,
                "tool_calls": [
                    tool_call("timeout", "virtuoso_eval_skill", json!({"skill_code": "nil", "timeout_secs": 121})),
                    tool_call("view", "virtuoso_eval_skill", json!({"skill_code": "nil", "verify_cellview": {"library": "lib", "cell": "\n", "view": "layout"}})),
                    tool_call("unknown", "virtuoso_eval_skill", json!({"skill_code": "nil", "project": "/other"})),
                    tool_call("bound", "virtuoso_eval_skill", json!({"skill_code": "nil"}))
                ]
            }),
        );
        assert!(request["tools"].as_array().unwrap().iter().any(|tool| {
            tool["function"]["name"] == "virtuoso_eval_skill"
                && tool["function"]["parameters"]["required"] == json!(["skill_code"])
        }));
        assert!(request["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("Never overwrite baseline cellviews"));
        let request = exchange(
            listener.accept().unwrap().0,
            reply("Received four observations."),
        );
        for (index, expected) in [
            "timeout_secs",
            "cellview",
            "do not match its schema",
            "No eligible CIW",
        ]
        .iter()
        .enumerate()
        {
            let observation: Value =
                serde_json::from_str(request["messages"][index + 3]["content"].as_str().unwrap())
                    .unwrap();
            assert_eq!(observation["status"], "error");
            assert!(observation["detail"]["receipt"]["error"]
                .as_str()
                .unwrap()
                .contains(expected));
        }
    });

    let model = Model::new(&base, "local-fake".into(), "fixture-model-secret".into()).unwrap();
    assert_eq!(
        run_turn(&directory, "Evaluate SKILL", &model).unwrap(),
        "Received four observations."
    );
    server.join().unwrap();
    let session = load(&directory).unwrap();
    assert_eq!(session.tool_observations.len(), 4);
    assert_eq!(session.tool_observations[3].tool, "virtuoso_eval_skill");
}

#[test]
fn model_dispatches_structured_oa_actions_with_validation() {
    let fixture = Fixture::new();
    let project = fixture.0.join("project");
    fs::create_dir(&project).unwrap();
    fs::write(project.join("cds.lib"), "").unwrap();
    let id = create_in(&fixture.0, None, Some(project.to_str().unwrap().into())).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let mut copy = json!({
            "src_library": "lib", "src_cell": "base", "src_view": "layout",
            "dst_library": "lib", "dst_cell": "base", "dst_view": "layout",
        });
        let mut set = json!({"library": "lib", "cell": "candidate", "view": "layout", "instance": "PM0", "params": {}});
        let copy_name = "virtuoso_copy_cellview";
        let set_name = "virtuoso_set_instance_params";
        let same = tool_call("same", copy_name, copy.clone());
        let empty = tool_call("empty", set_name, set.clone());
        copy["dst_cell"] = json!("candidate");
        set["params"] = json!({"w": "560n"});
        let good_copy = tool_call("copy", copy_name, copy.clone());
        let good_set = tool_call("set", set_name, set.clone());
        copy["unexpected"] = json!(true);
        set["timeout_secs"] = json!(121);
        let request = exchange(
            listener.accept().unwrap().0,
            json!({
                "role": "assistant", "content": null, "tool_calls": [
                    same, empty, good_copy, good_set,
                    tool_call("unknown", copy_name, copy), tool_call("timeout", set_name, set)
                ]
            }),
        );
        let tools = request["tools"].as_array().unwrap();
        for name in [copy_name, set_name] {
            let schema = &tools
                .iter()
                .find(|t| t["function"]["name"] == name)
                .unwrap()["function"]["parameters"];
            assert_eq!(schema["additionalProperties"], false);
            assert_eq!(schema["properties"]["timeout_secs"]["maximum"], 120);
        }
        let system = request["messages"][0]["content"].as_str().unwrap();
        assert!(system.contains(copy_name) && system.contains(set_name));

        let request = exchange(
            listener.accept().unwrap().0,
            reply("Received six observations."),
        );
        for (index, expected) in [
            "different cellviews",
            "non-empty",
            "No eligible CIW",
            "No eligible CIW",
            "do not match its schema",
            "timeout_secs",
        ]
        .iter()
        .enumerate()
        {
            let observation: Value =
                serde_json::from_str(request["messages"][index + 3]["content"].as_str().unwrap())
                    .unwrap();
            assert_eq!(observation["status"], "error");
            assert!(observation["detail"]["receipt"]["error"]
                .as_str()
                .unwrap()
                .contains(expected));
        }
    });
    let model = Model::new(&base, "local-fake".into(), "fixture-model-secret".into()).unwrap();
    assert_eq!(
        run_turn(&directory, "Copy and resize", &model).unwrap(),
        "Received six observations."
    );
    server.join().unwrap();
    assert_eq!(load(&directory).unwrap().tool_observations.len(), 6);
}

#[test]
fn eda_schemas_and_dispatch_reject_invalid_arguments() {
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, None).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let session = load(&directory).unwrap();
    let schemas = tools(false);
    for (tool, required) in [
        ("run_calibre_flow", json!(["library", "cell"])),
        ("run_spectre_compare", json!(["post_netlist"])),
    ] {
        let schema = schemas
            .as_array()
            .unwrap()
            .iter()
            .find(|schema| schema["function"]["name"] == tool)
            .unwrap();
        let parameters = &schema["function"]["parameters"];
        assert_eq!(parameters["additionalProperties"], false);
        assert_eq!(parameters["required"], required);
        assert_eq!(parameters["properties"]["timeout_secs"]["maximum"], 600);
        assert_eq!(
            execute(&directory, &session, &tool_call("invalid", tool, json!({})))["status"],
            "error"
        );
    }
    for (tool, args, expected) in [
        (
            "run_calibre_flow",
            json!({"library":"X","cell":"Y","stages":["foo"]}),
            "Tool arguments do not match its schema.",
        ),
        (
            "run_calibre_flow",
            json!({"library":"X","cell":"Y","project":"/tmp"}),
            "Tool arguments do not match its schema.",
        ),
        (
            "run_spectre_compare",
            json!({"post_netlist":"r.pex","timeout_secs":601}),
            "between 1 and 600",
        ),
        (
            "run_spectre_compare",
            json!({"post_netlist":"r.pex","ssh":"other"}),
            "Tool arguments do not match its schema.",
        ),
    ] {
        let result = execute(&directory, &session, &tool_call("invalid", tool, args));
        assert_eq!(result["status"], "error");
        assert!(
            result["error"].as_str().unwrap().contains(expected),
            "{result}"
        );
    }
}

#[test]
fn extract_pins_schema_and_runtime_dispatch() {
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, None).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let session = load(&directory).unwrap();
    let schemas = tools(false);
    let schema = schemas
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["function"]["name"] == "virtuoso_extract_pins")
        .unwrap();
    let parameters = &schema["function"]["parameters"];
    assert_eq!(parameters["additionalProperties"], false);
    assert_eq!(parameters["required"], json!(["library", "cell"]));
    assert_eq!(parameters["properties"]["view"]["default"], "layout");
    assert_eq!(parameters["properties"]["timeout_secs"]["default"], 60);
    assert_eq!(parameters["properties"]["timeout_secs"]["maximum"], 120);
    for (args, expected) in [
        (
            json!({"library":"lib"}),
            "Tool arguments do not match its schema.",
        ),
        (
            json!({"library":"lib","cell":"cell","project":"/tmp"}),
            "Tool arguments do not match its schema.",
        ),
        (
            json!({"library":"lib","cell":"cell","view":" "}),
            "nonblank printable ASCII",
        ),
        (
            json!({"library":"lib","cell":"cell","timeout_secs":121}),
            "between 1 and 120",
        ),
        (
            json!({"library":"lib","cell":"cell"}),
            "requires a bound project",
        ),
    ] {
        let call = tool_call("pins", "virtuoso_extract_pins", args);
        let result = execute(&directory, &session, &call);
        assert_eq!(result["status"], "error");
        assert!(
            result["error"].as_str().unwrap().contains(expected),
            "{result}"
        );
    }
}

#[test]
fn analog_router_schema_and_runtime_dispatch() {
    let schema = tools(false)
        .as_array()
        .unwrap()
        .iter()
        .find(|schema| schema["function"]["name"] == "analog_route_layout")
        .unwrap()["function"]["parameters"]
        .clone();
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(
        schema["anyOf"],
        json!([{"required": ["mode", "grid_width", "grid_height", "pitch_um", "nets"]},
               {"required": ["input_file"]}])
    );
    assert_eq!(
        schema["properties"]["nets"]["items"]["properties"]["pins"]["items"]["additionalProperties"],
        false
    );
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, None).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let session = load(&directory).unwrap();
    let mut args = json!({
        "mode": "analog_aware", "grid_width": 4, "grid_height": 4, "pitch_um": 0.2,
        "nets": [{"name": "signal", "pins": [{"x":0,"y":0,"layer":0}, {"x":2,"y":0,"layer":0}]}],
        "emit_skill": true
    });
    let invoke = |args| {
        execute(
            &directory,
            &session,
            &tool_call("route", "analog_route_layout", args),
        )
    };
    let receipt = invoke(args.clone());
    assert_eq!(receipt["status"], "ok");
    assert_eq!(receipt["result"]["metrics"]["total_wirelength_um"], 0.4);
    assert!(
        receipt["result"]["skill_preview"]
            .as_str()
            .unwrap()
            .contains("dbCreatePath")
    );
    args["nets"][0]["pins"][0]["unknown"] = json!(0);
    assert_eq!(invoke(args)["status"], "error");
}

#[test]
fn analog_router_loads_local_arguments_and_applies_explicit_overrides() {
    let fixture = Fixture::new();
    let project = fixture.0.to_str();
    let route = json!({
        "mode": "standard_astar", "grid_width": 4, "grid_height": 4, "pitch_um": 0.2,
        "nets": [{"name":"signal","pins":[{"x":0,"y":0,"layer":0},{"x":2,"y":0,"layer":1}]}],
        "via_cost": 20
    });
    std::fs::write(fixture.0.join("route.json"), route.to_string()).unwrap();
    let overrides = json!({"input_file": "route.json", "mode": "analog_aware",
                           "via_cost": 1.1, "emit_skill": true});
    let receipt = route_layout(None, project, &overrides.to_string()).unwrap();
    let mut direct = route;
    direct["mode"] = json!("analog_aware");
    direct["via_cost"] = json!(1.1);
    direct["emit_skill"] = json!(true);
    assert_eq!(
        receipt,
        route_layout(None, None, &direct.to_string()).unwrap()
    );
    assert!(receipt["skill_preview"].is_string());
    assert!(route_layout(Some("remote"), project, &overrides.to_string()).is_err());
    assert!(route_layout(None, project, r#"{"input_file":"../route.json"}"#).is_err());
    assert!(route_layout(None, project, r#"{"input_file":"route.json","unknown":0}"#).is_err());
}

#[test]
fn gnn_hints_feed_both_router_modes_on_the_same_ota_grid() {
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, None).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let session = load(&directory).unwrap();
    let call = |name, args| execute(&directory, &session, &tool_call("ota", name, args));
    let analysis = call(
        "gnn_analyze_netlist",
        json!({"netlist_text": crate::gnn_constraints::SMIC55_OTA}),
    );
    assert_eq!(analysis["status"], "ok", "{analysis}");
    let result = &analysis["result"];
    assert_eq!(result["device_count"], 6);
    let hints = result["router_hints"].as_object().unwrap();
    let pin = |x, y| json!({"x": x, "y": y, "layer": 0});
    let mut route = json!({
        "mode": "standard_astar", "grid_width": 13, "grid_height": 19, "pitch_um": 0.26,
        "nets": [
            {"name": "vinp", "pins": [pin(2,1), pin(2,9)]},
            {"name": "vinn", "pins": [pin(10,1), pin(10,9)]},
            {"name": "ibias", "pins": [pin(9,2), pin(9,8)]},
            {"name": "vout", "pins": [pin(1,15), pin(11,15)]},
            {"name": "mirror", "pins": [pin(1,11), pin(5,11), pin(5,13)]},
            {"name": "tail", "pins": [pin(5,2), pin(6,2), pin(7,2)]},
            {"name": "vdd", "pins": [pin(1,17), pin(11,17)]},
            {"name": "0", "pins": [pin(1,0), pin(11,0)]}
        ],
        "obstacles": [
            {"x1":2,"x2":2,"y1":3,"y2":7,"layer":0},
            {"x1":6,"x2":6,"y1":14,"y2":16,"layer":0}
        ],
        "layer_weights": [0.0, 0.25]
    });
    route.as_object_mut().unwrap().extend(hints.clone());
    let standard = call("analog_route_layout", route.clone());
    route["mode"] = json!("analog_aware");
    let guided = call("analog_route_layout", route);
    for receipt in [&standard, &guided] {
        assert_eq!(receipt["status"], "ok", "{receipt}");
        assert_eq!(receipt["result"]["routed_count"], 8);
        for metric in [
            "total_wirelength_um",
            "total_vias",
            "crosstalk_adjacencies",
            "symmetry_mismatch_um",
            "parasitic_cost_score",
        ] {
            assert!(
                receipt["result"]["metrics"][metric]
                    .as_f64()
                    .unwrap()
                    .is_finite()
            );
        }
    }
    let baseline = &standard["result"]["metrics"];
    let improved = &guided["result"]["metrics"];
    assert!(
        improved["symmetry_mismatch_um"].as_f64().unwrap()
            < baseline["symmetry_mismatch_um"].as_f64().unwrap(),
        "baseline={baseline}; guided={improved}"
    );
    assert!(
        improved["crosstalk_adjacencies"].as_u64().unwrap()
            < baseline["crosstalk_adjacencies"].as_u64().unwrap(),
        "baseline={baseline}; guided={improved}"
    );
}

#[test]
fn gnn_strictly_validates_source_and_bound_project_path() {
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, fixture.0.to_str().map(str::to_owned)).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let session = load(&directory).unwrap();
    let call = |args| {
        execute(
            &directory,
            &session,
            &tool_call("gnn", "gnn_analyze_netlist", args),
        )
    };
    for args in [
        json!({}),
        json!({"netlist_text": "text", "netlist_path": "local.scs"}),
        json!({"netlist_text": "text", "unknown": true}),
        json!({"netlist_path": "../outside.scs"}),
        json!({"netlist_path": fixture.0.join("absolute.scs")}),
    ] {
        assert_eq!(call(args)["status"], "error");
    }

    #[cfg(target_os = "linux")]
    {
        let run = fixture.0.join("basic-opamp.g13c8nt4");
        fs::create_dir(&run).unwrap();
        fs::write(run.join("input.scs"), crate::gnn_constraints::SMIC55_OTA).unwrap();
        std::os::unix::fs::symlink("/etc/passwd", fixture.0.join("outside.scs")).unwrap();
        assert_eq!(
            call(json!({"netlist_path": "outside.scs"}))["status"],
            "error"
        );
        let result = call(json!({
            "netlist_path": "basic-opamp.g13c8nt4/input.scs",
            "subckt": "basic_opamp"
        }));
        assert_eq!(result["status"], "ok", "{result}");
        assert_eq!(result["result"]["scope"], "top_level");
        assert_eq!(result["result"]["device_count"], 6);
    }
}

#[test]
fn spectre_sim_and_postlayout_schemas_match_dispatch_validation() {
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, Some(fixture.0.display().to_string())).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let session = load(&directory).unwrap();
    let schemas = tools(false);
    for (name, required) in [
        ("run_spectre_sim", json!(["netlist_path"])),
        ("diagnose_postlayout", json!(["pex_dir", "post_dir"])),
    ] {
        let schema = schemas
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["function"]["name"] == name)
            .unwrap();
        let parameters = &schema["function"]["parameters"];
        assert_eq!(parameters["additionalProperties"], false);
        assert_eq!(parameters["required"], required);
        let options = &parameters["properties"];
        if name == "run_spectre_sim" {
            assert_eq!(
                options["mode"]["enum"],
                json!(["dc_ac_opamp", "dc_only", "raw"])
            );
            assert_eq!(options["mode"]["default"], "dc_ac_opamp");
            assert_eq!(
                options["param_overrides"]["additionalProperties"]["type"],
                "string"
            );
            assert_eq!(options["timeout_secs"]["default"], 120);
            assert_eq!(options["timeout_secs"]["maximum"], 600);
        } else {
            assert_eq!(options["target_vout_range"]["default"], json!([0.45, 0.75]));
            assert_eq!(options["vdd_v"]["default"], 1.2);
        }
    }
    for (name, args, expected) in [
        ("run_spectre_sim", json!({}), "do not match its schema"),
        (
            "run_spectre_sim",
            json!({"netlist_path":"tb.scs", "mode":"tran"}),
            "do not match its schema",
        ),
        (
            "run_spectre_sim",
            json!({"netlist_path":"tb.scs", "param_overrides":{"foo":1}}),
            "do not match its schema",
        ),
        (
            "run_spectre_sim",
            json!({"netlist_path":"tb.scs", "timeout_secs":601}),
            "between 1 and 600",
        ),
        (
            "run_spectre_sim",
            json!({"netlist_path":"../tb.scs"}),
            "relative path within",
        ),
        (
            "run_spectre_sim",
            json!({"netlist_path":"tb.scs", "project":"/tmp"}),
            "do not match its schema",
        ),
        (
            "diagnose_postlayout",
            json!({"pex_dir":"."}),
            "do not match its schema",
        ),
        (
            "diagnose_postlayout",
            json!({"pex_dir":".", "post_dir":".", "target_vout_range":[0.4]}),
            "do not match its schema",
        ),
        (
            "diagnose_postlayout",
            json!({"pex_dir":".", "post_dir":".", "target_vout_range":[0.8, 0.4]}),
            "ordered voltages",
        ),
        (
            "diagnose_postlayout",
            json!({"pex_dir":".", "post_dir":".", "vdd_v":0}),
            "positive",
        ),
        (
            "diagnose_postlayout",
            json!({"pex_dir":"..", "post_dir":"."}),
            "relative project directory",
        ),
    ] {
        let receipt = execute(&directory, &session, &tool_call("invalid", name, args));
        assert_eq!(receipt["status"], "error");
        assert!(
            receipt["error"].as_str().unwrap().contains(expected),
            "{receipt}"
        );
    }
}

#[test]
fn layout_handoffs_preserve_full_skill_and_pin_geometry() {
    let fixture = Fixture::new();
    let project = fixture.0.to_str();
    let skill = "procedure(icAgentDrawAnalogRoute(cv) cv)\n".repeat(500);
    let route = persist_layout_output(
        None,
        project,
        "analog_route_layout",
        json!({"ok": true, "skill_preview": skill}),
    )
    .unwrap();
    let skill_path = route["skill_path"].as_str().unwrap();
    assert_eq!(fs::read_to_string(fixture.0.join(skill_path)).unwrap(), skill);

    let pins = json!({"ok": true, "instances": [{"name": "M1", "pins": []}]});
    let result = persist_layout_output(None, project, "virtuoso_extract_pins", pins.clone()).unwrap();
    let result_path = result["result_path"].as_str().unwrap();
    assert_eq!(read_json(&fixture.0.join(result_path)).unwrap(), Some(pins));
}

#[test]
fn postlayout_diagnosis_dispatch_uses_archived_miller_evidence() {
    let evidence = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/evidence");
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, Some(fixture.0.display().to_string())).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let session = load(&directory).unwrap();
    for (name, pex, dc, log, expected_vout, status) in [
        (
            "miller_ota_2stage",
            "smic55_miller_ota/post",
            "smic55_miller_ota_pex_fix/diagnosis/baseline-bias.dc",
            "smic55_miller_ota_pex_fix/diagnosis/baseline-spectre.log",
            1.086507746651813,
            "drift",
        ),
        (
            "miller_ota_2stage_pex_fix",
            "smic55_miller_ota_pex_fix/post",
            "smic55_miller_ota_pex_fix/post/bias.dc",
            "smic55_miller_ota_pex_fix/post/spectre.log",
            0.5983604403440881,
            "nominal",
        ),
    ] {
        let post = fixture.0.join(name);
        fs::create_dir_all(post.join("psf")).unwrap();
        fs::copy(evidence.join(dc), post.join("psf/bias.dc")).unwrap();
        fs::copy(evidence.join(log), post.join("spectre.log")).unwrap();
        let pex_dir = format!("{name}/pex");
        fs::create_dir(post.join("pex")).unwrap();
        for entry in fs::read_dir(evidence.join(pex)).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name();
            if [".pex.scs", ".pex", ".pxi"]
                .iter()
                .any(|ext| name.to_string_lossy().ends_with(ext))
            {
                fs::copy(entry.path(), post.join("pex").join(name)).unwrap();
            }
        }
        let receipt = execute(
            &directory,
            &session,
            &tool_call(
                name,
                "diagnose_postlayout",
                json!({"pex_dir": pex_dir, "post_dir": name}),
            ),
        );
        assert_eq!(receipt["status"], "ok", "{receipt}");
        let report = &receipt["result"];
        assert_eq!(report["operating_point"], status, "{report}");
        assert_eq!(report["errors"], 0);
        assert!((report["dc_nodes"]["vout"].as_f64().unwrap() - expected_vout).abs() < 1e-12);
        assert!(report["dc_nodes"]["out1"].is_number());
        assert!(report["dc_nodes"]["mirror"].is_number());
        assert_eq!(report["ir_drops"].as_array().unwrap().len(), 3);
        assert!(report["top_parasitic_nets"]
            .as_array()
            .unwrap()
            .iter()
            .any(|net| net["net"] == "out1" && net["resistor_count"].as_u64().unwrap() > 0));
        if status == "drift" {
            assert_eq!(report["findings"][0]["code"], "vout_rail_drift");
            assert_eq!(report["findings"][0]["toward_rail"], "vdd");
            assert!(!report["recommendations"].as_array().unwrap().is_empty());
        } else {
            assert_eq!(report["findings"], json!([]));
        }
        let top: Vec<_> = report["top_parasitic_nets"]
            .as_array()
            .unwrap()
            .iter()
            .take(3)
            .collect();
        println!(
            "{name} {}",
            json!({
                "operating_point": report["operating_point"],
                "dc_nodes": report["dc_nodes"],
                "errors": report["errors"], "warnings": report["warnings"],
                "ir_drops": report["ir_drops"],
                "findings": report["findings"], "top_parasitic_nets": top,
            })
        );
    }
}

#[test]
fn optimize_circuit_params_schema_and_dispatch() {
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, Some(fixture.0.display().to_string())).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let session = load(&directory).unwrap();
    let schemas = tools(false);
    let schema = schemas
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["function"]["name"] == "optimize_circuit_params")
        .unwrap();
    let schema = &schema["function"]["parameters"];
    let properties = &schema["properties"];
    assert_eq!(
        schema["required"],
        json!(["netlist_path", "parameters", "constraints"])
    );
    for object in [
        schema,
        &properties["parameters"]["items"],
        &properties["constraints"]["items"],
        &properties["objective"],
    ] {
        assert_eq!(object["additionalProperties"], false);
    }
    assert_eq!(
        properties["parameters"]["items"]["properties"]["scale"]["default"],
        "log"
    );
    assert_eq!(
        properties["constraints"]["items"]["properties"]["op"]["enum"],
        json!([">=", "<=", "between"])
    );
    assert_eq!(properties["max_trials"]["default"], 16);
    assert_eq!(properties["max_trials"]["maximum"], 64);
    assert_eq!(properties["timeout_secs"]["maximum"], 600);

    let call = |args| {
        execute(
            &directory,
            &session,
            &tool_call("optimize", "optimize_circuit_params", args),
        )
    };
    let mut args = json!({
        "netlist_path": "missing.scs",
        "parameters": [{"name": "r_div", "min": 1.0, "max": 5.0, "initial": 2.0}],
        "constraints": [{"metric": "dc.tap", "op": "between", "min": 0.4, "max": 0.8}],
        "mode": "dc_only"
    });
    let receipt = call(args.clone());
    assert_eq!(receipt["status"], "error");
    assert!(
        receipt["error"].as_str().unwrap().contains("missing.scs"),
        "{receipt}"
    );
    args["parameters"][0]["unexpected"] = json!(1);
    let receipt = call(args);
    assert_eq!(receipt["status"], "error");
    assert_eq!(receipt["error"], "Tool arguments do not match its schema.");
}

#[test]
fn analog_placer_schema_and_runtime_dispatch() {
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, None).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let session = load(&directory).unwrap();
    let schemas = tools(false);
    let schema = schemas
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["function"]["name"] == "analog_place_layout")
        .unwrap();
    let schema = &schema["function"]["parameters"];
    let properties = &schema["properties"];
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(schema["required"], json!(["pdk_library"]));
    assert_eq!(
        schema["oneOf"],
        json!([{"required": ["netlist_path"]}, {"required": ["netlist_text"]}])
    );
    assert_eq!(
        schema["else"]["required"],
        json!(["target_library", "target_cell"])
    );
    assert_eq!(properties["emit_skill"]["default"], true);
    assert_eq!(properties["min_clearance_um"]["default"], 2.0);
    assert_eq!(properties["pair_x_offset_um"]["exclusiveMinimum"], 0);
    assert_eq!(
        properties["on_chip_passives"]["items"]["additionalProperties"],
        false
    );

    let call = |args| {
        execute(
            &directory,
            &session,
            &tool_call("place", "analog_place_layout", args),
        )
    };
    let input = json!({
        "netlist_text": crate::gnn_constraints::SMIC55_OTA,
        "pdk_library": "smic55llrf_121825",
        "emit_skill": false,
    });
    let receipt = call(input.clone());
    assert_eq!(receipt["status"], "ok", "{receipt}");
    assert_eq!(receipt["result"]["device_count"], 6);
    assert_eq!(receipt["result"]["symmetry_error_um"], 0.0);
    assert_eq!(receipt["result"]["overlap_count"], 0);
    assert!(receipt["result"].get("skill_preview").is_none());

    let mut invalid = input.clone();
    invalid["emit_skill"] = json!(true);
    assert!(call(invalid)["error"]
        .as_str()
        .unwrap()
        .contains("target_library"));
    let mut invalid = input;
    invalid["extra"] = json!(true);
    assert_eq!(
        call(invalid)["error"],
        "Tool arguments do not match its schema."
    );
}

#[test]
fn analog_placer_dispatch_reads_only_bound_project_netlists() {
    let fixture = Fixture::new();
    let external = Fixture::new();
    let text = include_str!("../docs/evidence/smic55_opamp_pex/source.cdl");
    fs::write(fixture.0.join("ota.cdl"), text).unwrap();
    fs::write(external.0.join("ota.cdl"), text).unwrap();
    std::os::unix::fs::symlink(external.0.join("ota.cdl"), fixture.0.join("external.cdl")).unwrap();
    let id = create_in(&fixture.0, None, fixture.0.to_str().map(str::to_owned)).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let session = load(&directory).unwrap();
    let call = |path: &str| {
        execute(
            &directory,
            &session,
            &tool_call(
                "place",
                "analog_place_layout",
                json!({
                    "netlist_path": path, "subckt": "basic_opamp", "pdk_library": "smic55llrf_121825",
                    "target_library": "TestLayout", "target_cell": "candidate"
                }),
            ),
        )
    };
    let receipt = call("ota.cdl");
    assert_eq!(receipt["status"], "ok", "{receipt}");
    assert_eq!(receipt["result"]["device_count"], 6);
    assert!(receipt["result"]["skill_preview"]
        .as_str()
        .unwrap()
        .contains("dbSave(cv)"));
    for path in [
        "../ota.cdl",
        "external.cdl",
        external.0.join("ota.cdl").to_str().unwrap(),
    ] {
        assert_eq!(call(path)["status"], "error", "{path}");
    }
}

#[test]
fn paper_spec_pipeline_dispatches_miller_cdl_through_gnn_and_placement() {
    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, Some(fixture.0.display().to_string())).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let session = load(&directory).unwrap();
    let call = |name, args| execute(&directory, &session, &tool_call("pipeline", name, args));

    let schema = tools(false)
        .as_array()
        .unwrap()
        .iter()
        .find(|schema| schema["function"]["name"] == "parse_paper_spec")
        .unwrap()["function"]["parameters"]
        .clone();
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(
        schema["oneOf"],
        json!([{"required":["paper_path"]}, {"required":["paper_text"]}])
    );

    fs::write(
        fixture.0.join("paper.md"),
        crate::paper_spec::MILLER_EXCERPT,
    )
    .unwrap();
    let parse = call("parse_paper_spec", json!({"paper_path": "paper.md"}));
    assert_eq!(parse["status"], "ok", "{parse}");
    let paper = &parse["result"];
    assert_eq!(paper["requires_human_netlist_review"], true);
    assert_eq!(paper["topology_class"], "two_stage_miller_ota");

    let gnn = call(
        "gnn_analyze_netlist",
        json!({
            "netlist_text": paper["starter_cdl"], "subckt": paper["starter_subckt"]
        }),
    );
    assert_eq!(gnn["status"], "ok", "{gnn}");
    assert_eq!(gnn["result"]["device_count"], 8);
    let pairs: Vec<_> = gnn["result"]["symmetry_device_pairs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pair| pair["devices"].clone())
        .collect();
    assert!(pairs.contains(&json!(["MN1", "MN2"])), "{gnn}");

    let place = call(
        "analog_place_layout",
        json!({
            "netlist_text": paper["starter_cdl"], "subckt": gnn["result"]["resolved_subckt"],
            "pdk_library": paper["target_pdk"], "symmetry_pairs": pairs,
            "target_library": "TestLayout", "target_cell": "paper_miller_candidate"
        }),
    );
    assert_eq!(place["status"], "ok", "{place}");
    assert_eq!(place["result"]["device_count"], 8);
    assert_eq!(place["result"]["overlap_count"], 0);
    assert_eq!(place["result"]["symmetry_error_um"], 0.0);
    let skill = place["result"]["skill_preview"].as_str().unwrap();
    assert!(skill.contains("dbCreateParamInst"));
    assert!(skill.contains("dbSave(cv)"));
    assert!(skill.contains("\"paper_miller_candidate\""));

    let optimize = call(
        "optimize_circuit_params",
        json!({
            "netlist_path": "paper_testbench.scs",
            "parameters": paper["optimizer_parameters"], "constraints": paper["optimizer_constraints"]
        }),
    );
    assert_eq!(optimize["status"], "error");
    assert!(
        optimize["error"]
            .as_str()
            .unwrap()
            .contains("paper_testbench.scs"),
        "{optimize}"
    );
}

#[test]
fn paper_spec_dispatch_rejects_invalid_sources_and_workspace_escape() {
    let fixture = Fixture::new();
    let external = Fixture::new();
    let outside = external.0.join("paper.txt");
    fs::write(&outside, "CMOS inverter").unwrap();
    std::os::unix::fs::symlink(&outside, fixture.0.join("external.txt")).unwrap();
    let id = create_in(&fixture.0, None, Some(fixture.0.display().to_string())).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let session = load(&directory).unwrap();
    for args in [
        json!({}),
        json!({"paper_path": "x.txt", "paper_text": "CMOS inverter"}),
        json!({"paper_text": " ", "target_pdk": "smic55llrf_121825"}),
        json!({"paper_text": "CMOS inverter", "target_pdk": "invalid"}),
        json!({"paper_text": "CMOS inverter", "unexpected": true}),
        json!({"paper_path": "x.docx"}),
        json!({"paper_path": "../paper.txt"}),
        json!({"paper_path": "external.txt"}),
        json!({"paper_path": outside}),
    ] {
        let receipt = execute(
            &directory,
            &session,
            &tool_call("paper", "parse_paper_spec", args),
        );
        assert_eq!(receipt["status"], "error");
    }
}

#[test]
fn paper_spec_dispatch_extracts_a_searchable_pdf_when_converter_is_installed() {
    use std::fmt::Write as _;

    let fixture = Fixture::new();
    let id = create_in(&fixture.0, None, Some(fixture.0.display().to_string())).unwrap();
    let directory = session_dir(&fixture.0, &id).unwrap();
    let session = load(&directory).unwrap();
    let stream = "BT /F1 12 Tf 30 80 Td (CMOS inverter. Supply voltage: 1.2 V.) Tj ET";
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 400 100] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>".to_owned(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
        format!("<< /Length {} >>\nstream\n{stream}\nendstream", stream.len()),
    ];
    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        writeln!(pdf, "{} 0 obj\n{object}\nendobj", index + 1).unwrap();
    }
    let xref = pdf.len();
    writeln!(pdf, "xref\n0 6\n0000000000 65535 f ").unwrap();
    for offset in offsets {
        writeln!(pdf, "{offset:010} 00000 n ").unwrap();
    }
    writeln!(
        pdf,
        "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF"
    )
    .unwrap();
    fs::write(fixture.0.join("paper.pdf"), pdf).unwrap();
    let receipt = execute(
        &directory,
        &session,
        &tool_call(
            "paper",
            "parse_paper_spec",
            json!({"paper_path": "paper.pdf"}),
        ),
    );
    if std::process::Command::new("pdftotext")
        .arg("-v")
        .output()
        .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
    {
        assert_eq!(receipt["status"], "error");
        assert_eq!(receipt["error"], "Install pdftotext or supply paper_text.");
    } else {
        assert_eq!(receipt["status"], "ok", "{receipt}");
        assert_eq!(receipt["result"]["topology_class"], "cmos_inverter");
        assert_eq!(receipt["result"]["extracted_specs"]["vdd_v"], 1.2);
    }
}
