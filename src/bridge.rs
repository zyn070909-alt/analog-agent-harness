//! Virtuoso Bridge session selection and authenticated CIW requests.

pub(crate) mod sandbox;
use hmac::{Hmac, Mac};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::Sha256;
use std::{
    collections::BTreeMap,
    env, fs,
    io::{Read, Write},
    net::{Ipv4Addr, Shutdown, TcpStream},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

type BridgeResult<T> = Result<T, String>;
type Signature = Hmac<Sha256>;

const INSPECT: &str = include_str!("bridge/inspect.sh");
const RESPONSE_LIMIT: u64 = 8 * 1024 * 1024;
const CIW_LOG_DELTA: &str = r#"
set -eu
log=$(tr '\000' '\n' < "/proc/$1/cmdline" | awk 'next_arg {print; exit} $0 == "-log" {next_arg=1}')
[ -n "$log" ]
case "$log" in /*) ;; *) log="$2/$log" ;; esac
[ -f "$log" ]
size=$(stat -Lc %s -- "$log")
if [ "$#" -eq 2 ]; then
    printf '%s\n' "$size"
else
    # The Bridge reply can arrive before Virtuoso flushes its CIW log.
    for unused in 1 2 3 4 5 6 7 8 9 10; do
        [ "$size" -le "$3" ] || break
        sleep 0.2
        size=$(stat -Lc %s -- "$log")
    done
    [ "$size" -gt "$3" ] || exit 0
    start=$3
    if [ "$((size - start))" -gt 8192 ]; then start=$((size - 8192)); fi
    tail -c "+$((start + 1))" -- "$log" | head -c "$((size - start))"
fi
"#;

struct Target<'a> {
    ssh: Option<&'a str>,
    deadline: Instant,
    request_timeout_secs: u64,
}

impl Target<'_> {
    fn remaining(&self) -> BridgeResult<Duration> {
        self.deadline
            .checked_duration_since(Instant::now())
            .filter(|duration| !duration.is_zero())
            .ok_or_else(|| "Virtuoso Bridge request timed out".into())
    }

    fn ssh_args(&self) -> [&'static str; 4] {
        ["-o", "BatchMode=yes", "-o", "ControlPath=none"]
    }

    fn timed(&self, executable: &str) -> BridgeResult<Command> {
        let mut command = Command::new("timeout");
        command.args([
            "--kill-after=1s",
            &format!("{:.6}s", self.remaining()?.as_secs_f64()),
            executable,
        ]);
        Ok(command)
    }

    fn host(&self, script: &str, args: &[&str], input: &[u8]) -> BridgeResult<Vec<u8>> {
        let mut command;
        if let Some(host) = self.ssh {
            command = self.timed("ssh")?;
            let remote = std::iter::once("sh")
                .chain(["-c", script, "bridge"])
                .chain(args.iter().copied())
                .map(shell_quote)
                .collect::<Vec<_>>()
                .join(" ");
            command
                .args(self.ssh_args())
                .args(["-T", "--", host, &remote]);
        } else {
            command = self.timed("sh")?;
            command.args(["-c", script, "bridge"]).args(args);
        }
        run(&mut command, input)
    }

    fn exchange(&self, port: u16, request: Value) -> BridgeResult<Vec<u8>> {
        let input = serde_json::to_vec(&request).map_err(|_| "Cannot encode Bridge request")?;
        if let Some(host) = self.ssh {
            let mut command = self.timed("ssh")?;
            command.args(self.ssh_args()).args([
                "-T",
                "-W",
                &format!("127.0.0.1:{port}"),
                "--",
                host,
            ]);
            return run(&mut command, &input);
        }
        let mut stream =
            TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), self.remaining()?)
                .map_err(|_| "Could not connect to the local Bridge daemon")?;
        stream
            .set_write_timeout(Some(self.remaining()?))
            .map_err(|_| "Could not set Bridge write timeout")?;
        stream
            .write_all(&input)
            .map_err(|_| "Could not send Bridge request")?;
        stream
            .shutdown(Shutdown::Write)
            .map_err(|_| "Could not complete Bridge request")?;
        let mut response = Vec::new();
        let mut chunk = [0; 8192];
        loop {
            stream
                .set_read_timeout(Some(self.remaining()?))
                .map_err(|_| "Could not set Bridge read timeout")?;
            let count = stream
                .read(&mut chunk)
                .map_err(|_| "Bridge response timed out or disconnected")?;
            if count == 0 {
                break;
            }
            response.extend_from_slice(&chunk[..count]);
            if response.len() as u64 > RESPONSE_LIMIT {
                return Err("Bridge reply exceeds the response limit".into());
            }
        }
        Ok(response)
    }
}

fn run(command: &mut Command, input: &[u8]) -> BridgeResult<Vec<u8>> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("Could not run Bridge transport: {error}"))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or("Bridge transport has no stdout")?;
    let reader = thread::spawn(move || {
        let mut output = Vec::new();
        stdout
            .by_ref()
            .take(RESPONSE_LIMIT + 1)
            .read_to_end(&mut output)?;
        Ok::<_, std::io::Error>(output)
    });
    let written = child
        .stdin
        .take()
        .ok_or("Bridge transport has no stdin")?
        .write_all(input);
    let status = child
        .wait()
        .map_err(|_| "Could not wait for Bridge transport")?;
    let output = reader
        .join()
        .map_err(|_| "Bridge transport reader failed")?
        .map_err(|_| "Could not read Bridge transport response")?;
    match status.code() {
        Some(0) if written.is_ok() && output.len() as u64 <= RESPONSE_LIMIT => Ok(output),
        Some(66) => Err("The target project has no readable cds.lib".into()),
        Some(124 | 137) => Err("Virtuoso Bridge request timed out".into()),
        _ => Err(format!("Bridge transport failed ({status})")),
    }
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

#[derive(Debug)]
struct Session {
    profile: String,
    ciw: u32,
    daemon: Option<(u32, u16)>,
    workdir: String,
    setup: String,
}

struct Project {
    host: String,
    user: String,
    cdslib: String,
    sessions: Vec<Session>,
}

fn inspect(target: &Target, project: &str, profile: Option<&str>) -> BridgeResult<Project> {
    let output = target.host(INSPECT, &[project], &[])?;
    let output =
        std::str::from_utf8(&output).map_err(|_| "Bridge host returned non-UTF-8 paths")?;
    let fields: Vec<&str> = output
        .strip_suffix('\0')
        .ok_or("Incomplete Bridge host inspection")?
        .split('\0')
        .collect();
    let [host, user, cdslib, records @ ..] = fields.as_slice() else {
        return Err("Incomplete Bridge host identity".into());
    };
    let mut sessions = Vec::new();
    for row in records.chunks(7) {
        let [owned, name, ciw, workdir, setup, daemon, port] = row else {
            return Err("Incomplete Bridge process record".into());
        };
        // Implicit selection is limited to Harness sessions. A legacy session
        // requires its exact, explicitly authorized profile.
        match profile {
            Some(profile) if profile == *name => (),
            None if *owned == "1" => (),
            _ => continue,
        }
        let ciw = ciw.parse().map_err(|_| "Invalid Bridge CIW process ID")?;
        let daemon = daemon
            .parse()
            .ok()
            .zip(port.parse::<u16>().ok().filter(|port| *port > 0));
        if let Some(port) = crate::tracing_store::project().and_then(|p| p.port()) {
            if daemon.map(|(_, n)| n) != Some(port) {
                continue;
            }
        }
        sessions.push(Session {
            profile: (*name).into(),
            ciw,
            daemon,
            workdir: (*workdir).into(),
            setup: (*setup).into(),
        });
    }
    Ok(Project {
        host: (*host).into(),
        user: (*user).into(),
        cdslib: (*cdslib).into(),
        sessions,
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn mac(token: &[u8], fields: &[&[u8]]) -> Signature {
    let mut signature = Signature::new_from_slice(token).expect("HMAC accepts keys of any length");
    for field in fields {
        signature.update(field.len().to_string().as_bytes());
        signature.update(b":");
        signature.update(field);
    }
    signature
}

fn call(
    target: &Target,
    port: u16,
    token: &[u8],
    skill: Option<&str>,
    instance: Option<&str>,
) -> BridgeResult<Vec<u8>> {
    let mut random = [0; 16];
    fs::File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut random))
        .map_err(|_| "Could not generate a Bridge nonce")?;
    let nonce = hex(&random);
    let n = nonce.as_bytes();
    let mut payload = json!({"proto": 1, "nonce": nonce});
    let signature = if let Some(skill) = skill {
        let timeout = target
            .remaining()?
            .as_secs_f64()
            .min(target.request_timeout_secs as f64);
        let formatted = format!("{timeout:.6}");
        payload["skill"] = json!(skill);
        payload["timeout"] = json!(timeout);
        if let Some(instance) = instance {
            payload["op"] = json!("execute");
            payload["daemon_instance"] = json!(instance);
            mac(
                token,
                &[
                    b"vb1-execute",
                    b"1",
                    n,
                    instance.as_bytes(),
                    formatted.as_bytes(),
                    skill.as_bytes(),
                ],
            )
        } else {
            mac(
                token,
                &[
                    b"vb1-request",
                    b"1",
                    n,
                    formatted.as_bytes(),
                    skill.as_bytes(),
                ],
            )
        }
    } else {
        payload["op"] = json!("hello");
        mac(token, &[b"vb1-hello", b"1", n])
    };
    payload["mac"] = json!(hex(&signature.finalize().into_bytes()));
    let response = target.exchange(port, payload)?;
    let Some((status, rest)) = response.split_first() else {
        return Err("Bridge returned an empty reply".into());
    };
    let (signature, body) = rest
        .split_at_checked(64)
        .ok_or("Bridge reply has no authentication tag")?;
    let signature = signature
        .chunks_exact(2)
        .map(|chunk| {
            std::str::from_utf8(chunk)
                .ok()
                .and_then(|value| u8::from_str_radix(value, 16).ok())
        })
        .collect::<Option<Vec<_>>>()
        .ok_or("Bridge reply has an invalid authentication tag")?;
    mac(token, &[b"vb1-response", n, &[*status], body])
        .verify_slice(&signature)
        .map_err(|_| "Bridge reply authentication failed")?;
    if *status != 2 {
        let detail = String::from_utf8_lossy(&body[..body.len().min(1024)]);
        let detail = detail.trim();
        let reason = "The authenticated Bridge reported a CIW error or busy state";
        return Err(if detail.is_empty() || detail == "nil" {
            reason.into()
        } else {
            format!("{reason}: {detail}")
        });
    }
    Ok(body.to_vec())
}

pub(crate) fn skill_string(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn skill_list(bytes: &[u8]) -> BridgeResult<Vec<Value>> {
    fn read_value(input: &mut &str, depth: u8) -> Option<Value> {
        *input = input.trim_start();
        if depth > 8 {
            return None;
        }
        match input.as_bytes().first()? {
            b'(' => {
                *input = &input[1..];
                let mut values = Vec::new();
                while !input.trim_start().starts_with(')') {
                    values.push(read_value(input, depth + 1)?);
                }
                *input = &input.trim_start()[1..];
                Some(json!(values))
            }
            b'"' => {
                let mut escaped = false;
                let end = input
                    .as_bytes()
                    .iter()
                    .enumerate()
                    .skip(1)
                    .find_map(|(i, byte)| {
                        let closes = !escaped && *byte == b'"';
                        escaped = !escaped && *byte == b'\\';
                        closes.then_some(i + 1)
                    })?;
                let mut value = String::new();
                let mut chars = input[1..end - 1].chars();
                while let Some(ch) = chars.next() {
                    value.push(if ch == '\\' {
                        match chars.next()? {
                            'n' => '\n',
                            'r' => '\r',
                            't' => '\t',
                            escaped => escaped,
                        }
                    } else {
                        ch
                    });
                }
                *input = &input[end..];
                Some(json!(value))
            }
            _ => {
                let end = input
                    .find(|c: char| c.is_whitespace() || matches!(c, '(' | ')'))
                    .unwrap_or(input.len());
                let (atom, rest) = input.split_at(end);
                *input = rest;
                match atom {
                    "nil" => Some(Value::Null),
                    _ => atom
                        .parse::<u64>()
                        .map(|n| json!(n))
                        .or_else(|_| atom.parse::<i64>().map(|n| json!(n)))
                        .ok()
                        .or_else(|| {
                            atom.parse::<f64>()
                                .ok()
                                .filter(|n| n.is_finite())
                                .map(|n| json!(n))
                        }),
                }
            }
        }
    }
    let mut input = std::str::from_utf8(bytes).map_err(|_| "The CIW result is not UTF-8")?;
    match read_value(&mut input, 0) {
        Some(Value::Array(values)) if input.trim().is_empty() => Ok(values),
        _ => Err("Unexpected CIW result; expected a SKILL list".into()),
    }
}

const TOKEN: &str = r#"
set -eu
d=$HOME/.virtuoso-bridge
f=$d/bridge_token
uid=$(id -u)
[ -d "$d" ] && [ ! -L "$d" ] && [ "$(stat -c '%u:%a' "$d")" = "$uid:700" ]
[ -f "$f" ] && [ ! -L "$f" ] && [ "$(stat -c '%u:%a' "$f")" = "$uid:600" ]
cat -- "$f"
"#;

fn with_authenticated_ciw<T>(
    target: &Target,
    session: &Session,
    operation: impl FnOnce(&dyn Fn(&str) -> BridgeResult<Vec<Value>>) -> BridgeResult<T>,
) -> BridgeResult<T> {
    let (_, port) = session
        .daemon
        .ok_or("The selected CIW exists but its Bridge daemon is not ready")?;
    let token = target
        .host(TOKEN, &[], &[])
        .map_err(|_| "The target Bridge token is unavailable or lacks private permissions")?;
    let token = std::str::from_utf8(&token)
        .map_err(|_| "Invalid target Bridge token")?
        .trim();
    if token.len() != 64 || !token.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("Invalid target Bridge token".into());
    }
    let capabilities: Value =
        serde_json::from_slice(&call(target, port, token.as_bytes(), None, None)?)
            .map_err(|_| "Invalid Bridge capabilities")?;
    if capabilities["proto"] != 1
        || capabilities["auth"] != "on"
        || capabilities["virtuoso_pid"]
            .as_u64()
            .is_some_and(|pid| pid != u64::from(session.ciw))
    {
        return Err("Bridge authentication capabilities conflict with the selected CIW".into());
    }
    let instance = match capabilities["instance_bound_requests"].as_u64() {
        Some(1) => Some(
            capabilities["daemon_instance"]
                .as_str()
                .filter(|value| {
                    value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
                .ok_or("Invalid Bridge daemon instance ID")?,
        ),
        None | Some(0) if capabilities["instance_record"].is_null() => None,
        _ => return Err("Unsupported Bridge instance binding".into()),
    };
    let eval = |skill: &str| {
        let response = call(target, port, token.as_bytes(), Some(skill), instance)?;
        skill_list(&response)
    };
    let identity = eval("list(1+2 ipcGetPid() getWorkingDir())")?;
    let matches = matches!(identity.as_slice(), [sum, pid, directory]
        if sum == &json!(3) && pid == &json!(session.ciw) &&
        directory.as_str().is_some_and(|cwd| cwd.trim_end_matches('/') == session.workdir.trim_end_matches('/')));
    if !matches {
        return Err(
            "The authenticated CIW does not match the selected process and working directory"
                .into(),
        );
    }

    operation(&eval)
}

fn read_cellview(
    eval: &dyn Fn(&str) -> BridgeResult<Vec<Value>>,
    view: &[String],
) -> BridgeResult<Value> {
    let names = view
        .iter()
        .map(|name| skill_string(name))
        .collect::<Vec<_>>()
        .join(" ");
    let data = eval(&format!(
        "let((cv result) cv=dbOpenCellViewByType({names} nil \"r\") \
     when(cv result=list(cv~>libName cv~>cellName cv~>viewName \
     mapcar(lambda((i) list(i~>name i~>libName i~>cellName)) cv~>instances) \
     mapcar(lambda((term) term~>name) cv~>terminals)) dbClose(cv) result))"
    ))
    .map_err(|error| format!("Could not read the requested cellview: {error}"))?;
    decode_cellview(&data, view)
}

fn decode_cellview(data: &[Value], view: &[String]) -> BridgeResult<Value> {
    let [library, cell, name, instances, ports] = data else {
        return Err("Incomplete CIW cellview result".into());
    };
    if [&library, &cell, &name]
        .iter()
        .zip(view)
        .any(|(a, b)| a.as_str() != Some(b))
    {
        return Err("The CIW returned a different cellview".into());
    }
    let mut rows = Vec::new();
    for row in oa_list(instances)? {
        let Some([name, library, cell]) = row.as_array().map(Vec::as_slice) else {
            return Err("Malformed instance in OA readback".into());
        };
        if ![name, library, cell].iter().all(|value| value.is_string()) {
            return Err("Malformed instance name or master in OA readback".into());
        }
        rows.push(json!({"name": name, "library": library, "cell": cell}));
    }
    let ports = oa_list(ports)?;
    if !ports.iter().all(Value::is_string) {
        return Err("Malformed terminal in OA readback".into());
    }
    Ok(json!({
        "cellview": {"library": library, "cell": cell, "view": name},
        "instances": rows, "ports": ports
    }))
}

fn ciw_receipt(project: &Project, session: &Session, started: bool) -> Value {
    let (daemon, port) = session.daemon.expect("authenticated daemon");
    json!({
        "ok": true, "host": project.host, "user": project.user,
        "project": Path::new(&project.cdslib).parent(), "cds_lib": project.cdslib,
        "profile": session.profile, "workdir": session.workdir,
        "setup": session.setup, "ciw_pid": session.ciw, "daemon_pid": daemon,
        "daemon_port": port, "started": started, "ciw_eval": 3
    })
}

fn wrap_skill(code: &str) -> String {
    // The reader can return nil for incomplete syntax or stop at the first
    // form. Inspect a quoted form for both markers before evaluating its body.
    let source = skill_string(&format!("'(icAgentStart (progn\n{code}\n) icAgentEnd)"))
        .replace("\r\n", "\n")
        .replace(['\r', '\n'], "\\n");
    format!(
        concat!(
            r#"let((parsed outcome) parsed=errset(evalstring({source}) t) parsed=car(parsed) "#,
            r#"if(listp(parsed) && length(parsed)==3 && car(parsed)=='icAgentStart "#,
            r#"&& caddr(parsed)=='icAgentEnd then outcome=errset(eval(cadr(parsed)) t) "#,
            r#"if(outcome then list("ok" sprintf(nil "%L" car(outcome))) "#,
            r#"else list("error" sprintf(nil "%L" errset.errset))) "#,
            r#"else list("error" "Invalid or incomplete SKILL syntax")))"#
        ),
        source = source
    )
}

fn evaluate_and_verify(
    eval: &dyn Fn(&str) -> BridgeResult<Vec<Value>>,
    log_delta: impl FnOnce() -> Vec<u8>,
    answer: &mut Value,
    skill_code: &str,
    view: Option<&[String]>,
) -> BridgeResult<()> {
    let values = eval(&wrap_skill(skill_code));
    let values = match values {
        Ok(values) => values,
        Err(error) => return Err(with_ciw_errors(&error, &log_delta())),
    };
    match values.as_slice() {
        [kind, Value::String(result)] if kind == "ok" => {
            answer["result"] = json!(result);
            if let Some(view) = view {
                match read_cellview(eval, view) {
                    Ok(verification) => answer["verification"] = verification,
                    Err(error) => {
                        answer["ok"] = json!(false);
                        answer["evaluation_ok"] = json!(true);
                        answer["error"] = json!(error);
                    }
                }
            }
        }
        [kind, Value::String(error)] if kind == "error" => {
            answer["ok"] = json!(false);
            answer["error"] = json!(with_ciw_errors(error, &log_delta()));
        }
        _ => return Err("Unexpected CIW evaluation result".into()),
    }
    Ok(())
}

fn with_ciw_errors(error: &str, log_delta: &[u8]) -> String {
    let log = String::from_utf8_lossy(log_delta);
    let mut lines: Vec<_> = log
        .lines()
        .rev()
        .filter_map(|line| line.strip_prefix(r"\e ").map(str::trim))
        .filter(|line| !line.is_empty())
        .take(4)
        .collect();
    if lines.is_empty() {
        return error.to_owned();
    }
    lines.reverse();
    let detail = lines.join("\n");
    format!(
        "{error}\nRecent CIW errors:\n{}",
        &detail[..detail.floor_char_boundary(2048)]
    )
}

/// Use the single Harness-owned CIW with the bound project table. The PID
/// and working-directory check runs in the same CIW evaluation as each action.
pub(crate) fn with_opamp_ciw<T>(
    ssh: Option<&str>,
    directory: &str,
    operation: impl FnOnce(&dyn Fn(&str) -> BridgeResult<Vec<Value>>, Value) -> BridgeResult<T>,
) -> BridgeResult<T> {
    let target = Target {
        ssh,
        deadline: Instant::now() + Duration::from_secs(60),
        request_timeout_secs: 15,
    };
    let project = inspect(&target, directory, None)?;
    if Path::new(&project.cdslib).parent() != Some(Path::new(directory)) {
        return Err("The Spectre run and CIW are bound to different project directories".into());
    }
    let [session] = project.sessions.as_slice() else {
        return Err(
            "Native OA requires exactly one running Harness-owned CIW for the bound project".into(),
        );
    };
    with_authenticated_ciw(&target, session, |eval| {
        let guarded_eval = |skill: &str| {
            eval(&format!(
                "if(ipcGetPid() == {} && (getWorkingDir() == {} || getWorkingDir() == {}) then {} else list(\"error\" \"CIW identity changed\"))",
                session.ciw,
                skill_string(session.workdir.trim_end_matches('/')),
                skill_string(&format!("{}/", session.workdir.trim_end_matches('/'))),
                skill,
            ))
        };
        operation(
            &guarded_eval,
            json!({
                "host": project.host, "user": project.user, "cds_lib": project.cdslib,
                "profile": session.profile, "ciw_pid": session.ciw, "workdir": session.workdir
            }),
        )
    })
}

pub(crate) fn opamp_host(
    ssh: Option<&str>,
    script: &str,
    args: &[&str],
    input: &str,
) -> BridgeResult<String> {
    let target = Target {
        ssh,
        deadline: Instant::now() + Duration::from_secs(120),
        request_timeout_secs: 15,
    };
    String::from_utf8(target.host(script, args, input.as_bytes())?)
        .map_err(|error| format!("Invalid native Spectre output: {error}"))
}

fn oa_list(value: &Value) -> BridgeResult<&[Value]> {
    if value.is_null() {
        Ok(&[])
    } else {
        value
            .as_array()
            .map(Vec::as_slice)
            .ok_or_else(|| "Malformed collection in OA readback".into())
    }
}

const RESOURCES: [&str; 6] = [
    "ramic_bridge.il",
    "ramic_bridge_daemon_3.py",
    "ramic_owner.py",
    "ramic_paths.py",
    "ramic_registry.py",
    "ramic_request_recovery.py",
];
const RESOURCE_SUFFIX: &str = "virtuoso_bridge/virtuoso/basic/resources";

fn resources() -> BridgeResult<PathBuf> {
    let valid = |path: &Path| RESOURCES.iter().all(|name| path.join(name).is_file());
    if let Some(directory) = env::var_os("VB_HARNESS_RESOURCES") {
        let directory = PathBuf::from(directory);
        return valid(&directory).then_some(directory).ok_or_else(|| {
            "VB_HARNESS_RESOURCES lacks the installed Bridge daemon resources".into()
        });
    }
    if let Some(paths) = env::var_os("PATH") {
        for path in env::split_paths(&paths) {
            let Ok(executable) = fs::canonicalize(path.join("virtuoso-bridge")) else {
                continue;
            };
            let Some(prefix) = executable.parent().and_then(Path::parent) else {
                continue;
            };
            for python in fs::read_dir(prefix.join("lib"))
                .into_iter()
                .flatten()
                .flatten()
            {
                let packages = python.path().join("site-packages");
                let wheel = packages.join(RESOURCE_SUFFIX);
                if valid(&wheel) {
                    return Ok(wheel);
                }
                for entry in fs::read_dir(packages).into_iter().flatten().flatten() {
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    if !name.starts_with("__editable__.virtuoso_bridge-") || !name.ends_with(".pth")
                    {
                        continue;
                    }
                    for line in fs::read_to_string(entry.path()).unwrap_or_default().lines() {
                        let directory = Path::new(line).join(RESOURCE_SUFFIX);
                        if Path::new(line).is_absolute() && valid(&directory) {
                            return Ok(directory);
                        }
                    }
                }
            }
        }
    }
    Err("Could not locate the installed Virtuoso Bridge bootstrap resources; set VB_HARNESS_RESOURCES".into())
}

const PREPARE: &str = r#"
set -eu
umask 077
b=$HOME/.virtuoso-bridge
d=$b/analog-harness
mkdir -p -- "$d"
uid=$(id -u)
for folder in "$b" "$d"; do
    [ ! -L "$folder" ] && [ "$(stat -c '%u:%a' -- "$folder")" = "$uid:700" ] || exit 1
done
virtuoso=$(command -v virtuoso)
python=
for candidate in /usr/bin/python3.12 /usr/bin/python3.11 /usr/bin/python3; do
    if [ -x "$candidate" ]; then python=$candidate; break; fi
done
[ -n "$python" ]
session=$(mktemp -d "$d/ciw-XXXXXXXX")
printf '%s' "$1" > "$session/profile"
printf '%s\0' "$session" "$virtuoso" "$python"
"#;

fn cold_start(target: &Target, project: &Project, profile: &str) -> BridgeResult<(String, String)> {
    let resources = resources()?;
    let display = env::var("DISPLAY")
        .ok()
        .filter(|value| !value.is_empty())
        .ok_or("Starting Virtuoso requires a visible X11 DISPLAY")?;
    let preparation = String::from_utf8(target.host(PREPARE, &[profile], &[])?)
        .map_err(|_| "Invalid Bridge session directory")?;
    let fields: Vec<_> = preparation
        .strip_suffix('\0')
        .unwrap_or_default()
        .split('\0')
        .collect();
    let [directory, virtuoso, python] = fields.as_slice() else {
        return Err("Incomplete Bridge startup paths".into());
    };
    if fields
        .iter()
        .any(|path| !path.starts_with('/') || path.chars().any(char::is_control))
    {
        return Err("Invalid Bridge startup paths".into());
    }
    let mut files = Vec::new();
    for name in RESOURCES {
        let bytes = fs::read(resources.join(name))
            .map_err(|_| format!("Could not read the installed {name}"))?;
        files.push((name, bytes));
    }
    // These settings are the installed Bridge's loopback/auto-port setup.
    let mut setup = String::new();
    for (key, value) in [
        (
            "RB_DAEMON_PATH",
            format!("{directory}/ramic_bridge_daemon_3.py"),
        ),
        ("RB_PYTHON_PATH", (*python).into()),
        ("RB_PORT", "0".into()),
        ("RB_AUTO_PORT", "1".into()),
        ("RB_LISTEN_ALL", "0".into()),
        (
            "RB_IDENTITY_PATH",
            format!("{directory}/daemon_identity.txt"),
        ),
        ("RB_SCRATCH_ROOT", format!("{directory}/registry")),
    ] {
        setup.push_str(&format!(
            "setShellEnvVar(\"{key}\" {})\n",
            skill_string(&value)
        ));
    }
    setup.push_str(&format!(
        "load({})\n",
        skill_string(&format!("{directory}/ramic_bridge.il"))
    ));
    files.push(("virtuoso_setup.il", setup.into_bytes()));
    for (name, bytes) in files {
        target.host(
            r#"set -eu; umask 077; set -C; cat > "$1/$2""#,
            &[&directory, name],
            &bytes,
        )?;
    }

    const LAUNCH: &str = r#"
set -eu
cd -- "$1"
timeout 5s xdpyinfo >/dev/null
unset RB_ALLOW_UNAUTHENTICATED RB_TOKEN_PATH
exec "$3" -cdslib "$2" -log "$PWD/CIW.log" -restore "$PWD/virtuoso_setup.il"
"#;
    // User systemd owns the persistent GUI and the remote X11 forwarding
    // process. The transient unit name makes launch single-flight per target
    // project/profile on this client, even during slow CIW initialization.
    use sha2::Digest;
    let mut key = Sha256::new();
    for part in [
        project.host.as_str(),
        project.user.as_str(),
        project.cdslib.as_str(),
        profile,
    ] {
        key.update(part.as_bytes());
        key.update([0]);
    }
    let unit = format!("ic-agent-bridge-{}", hex(&key.finalize()[..16]));
    let mut command = target.timed("systemd-run")?;
    command.args([
        "--user",
        "--collect",
        "--quiet",
        "--unit",
        &unit,
        "--setenv",
        &format!("DISPLAY={display}"),
    ]);
    if let Some(authority) = env::var_os("XAUTHORITY") {
        command
            .arg("--setenv")
            .arg(format!("XAUTHORITY={}", authority.to_string_lossy()));
    }
    if let Some(host) = target.ssh {
        let remote = [
            "sh",
            "-c",
            LAUNCH,
            "bridge",
            directory,
            &project.cdslib,
            virtuoso,
        ]
        .iter()
        .map(|part| shell_quote(part))
        .collect::<Vec<_>>()
        .join(" ");
        command.arg("ssh").args(target.ssh_args()).args([
            "-X",
            "-T",
            "-o",
            "ForwardX11Timeout=0",
            "-o",
            "ServerAliveInterval=20",
            "-o",
            "ServerAliveCountMax=3",
            "--",
            host,
            &remote,
        ]);
    } else {
        command.args([
            "sh",
            "-c",
            LAUNCH,
            "bridge",
            directory,
            &project.cdslib,
            virtuoso,
        ]);
    }
    run(&mut command, &[])
        .map_err(|error| format!("Unable to launch Virtuoso unit {unit}: {error}"))?;
    Ok((unit, format!("{directory}/virtuoso_setup.il")))
}

fn validate_cellview(cellview: Option<&[String]>) -> BridgeResult<()> {
    if cellview.is_some_and(|names| {
        names.len() != 3
            || names.iter().any(|name| {
                name.trim().is_empty() || !name.bytes().all(|byte| matches!(byte, 32..=126))
            })
    }) {
        return Err(
            "A cellview requires three nonblank printable ASCII names: library, cell, view".into(),
        );
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CopyCellviewArgs {
    src_library: String,
    src_cell: String,
    src_view: String,
    dst_library: String,
    dst_cell: String,
    dst_view: String,
    #[serde(default)]
    overwrite: bool,
    timeout_secs: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SetInstanceParamsArgs {
    library: String,
    cell: String,
    view: String,
    instance: String,
    params: BTreeMap<String, String>,
    timeout_secs: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExtractPinsArgs {
    library: String,
    cell: String,
    view: Option<String>,
    #[serde(default)]
    include_pcell_parameters: bool,
    timeout_secs: Option<u64>,
}

fn extract_pins_skill(view: &[String], include_pcell_parameters: bool) -> String {
    let parameters = if include_pcell_parameters {
        r#"foreach(mapcar param inst~>master~>parameters~>value
          let((value)
            value=param~>value
            list(param~>name param~>valueType
              cond((stringp(value) value)
                   (floatp(value) sprintf(nil "%.17g" value))
                   (t sprintf(nil "%L" value))))))"#
    } else {
        "nil"
    };
    format!(
        r#"let((cv result rows pins box)
          cv=dbOpenCellViewByType({} "" "r")
          unless(cv error("Cannot open the requested cellview read-only"))
          unwindProtect(
            progn(
              foreach(inst cv~>instances
                pins=nil
                foreach(term inst~>master~>terminals
                  foreach(pin term~>pins
                    foreach(fig pin~>figs
                      when(fig~>bBox && fig~>layerName
                        box=dbTransformBBox(fig~>bBox inst~>transform)
                        pins=cons(list(term~>name fig~>layerName append(car(box) cadr(box))) pins)
                      )
                    )
                  )
                )
                box=inst~>bBox
                rows=cons(list(inst~>name inst~>libName inst~>cellName inst~>orient
                               inst~>xy append(car(box) cadr(box)) reverse(pins) {parameters}) rows)
              )
              box=cv~>bBox
              result=list(cv~>libName cv~>cellName cv~>viewName
                          append(car(box) cadr(box)) reverse(rows))
            )
            dbClose(cv)
          )
          result
        )"#,
        skill_names(view)
    )
}

fn coordinates<const N: usize>(value: &Value) -> BridgeResult<[f64; N]> {
    let values = value
        .as_array()
        .filter(|values| values.len() == N)
        .ok_or("Invalid OA coordinate array")?;
    let mut result = [0.0; N];
    for (coordinate, value) in result.iter_mut().zip(values) {
        *coordinate = value.as_f64().ok_or("Invalid OA coordinate")?;
    }
    Ok(result)
}

fn decode_pins(
    data: &[Value],
    view: &[String; 3],
    include_pcell_parameters: bool,
) -> BridgeResult<Value> {
    let [library, cell, view_name, bbox, instances] = data else {
        return Err("Incomplete CIW pin extraction result".into());
    };
    if [library, cell, view_name]
        .into_iter()
        .zip(view)
        .any(|(returned, requested)| returned.as_str() != Some(requested))
    {
        return Err("The CIW returned a different cellview".into());
    }
    let cell_bbox = coordinates::<4>(bbox)?;
    let mut rows = Vec::new();
    for row in oa_list(instances)? {
        let [name, lib, cell, orient, origin, bbox, pins, parameters] = oa_list(row)? else {
            return Err("Malformed instance in pin extraction".into());
        };
        if ![name, lib, cell, orient].into_iter().all(Value::is_string) {
            return Err("Malformed instance name, master, or orientation in pin extraction".into());
        }
        let mut shapes = Vec::new();
        for pin in oa_list(pins)? {
            let [terminal, layer, bbox] = oa_list(pin)? else {
                return Err("Malformed pin in pin extraction".into());
            };
            if !terminal.is_string() || !layer.is_string() {
                return Err("Malformed terminal or layer in pin extraction".into());
            }
            let [x1, y1, x2, y2] = coordinates::<4>(bbox)?;
            shapes.push(json!({
                "terminal": terminal, "layer": layer,
                "center_um": [x1 * 0.5 + x2 * 0.5, y1 * 0.5 + y2 * 0.5],
                "bbox_um": [x1, y1, x2, y2]
            }));
        }
        let mut instance = json!({
            "name": name, "lib": lib, "cell": cell, "orient": orient,
            "origin_um": coordinates::<2>(origin)?, "bbox_um": coordinates::<4>(bbox)?,
            "pins": shapes
        });
        if include_pcell_parameters {
            let mut properties = serde_json::Map::new();
            for property in oa_list(parameters)? {
                let [Value::String(name), Value::String(kind), Value::String(value)] =
                    oa_list(property)?
                else {
                    return Err("Malformed PCell parameter in pin extraction".into());
                };
                properties.insert(name.clone(), json!({"type": kind, "value": value}));
            }
            instance["pcell_parameters"] = Value::Object(properties);
        }
        rows.push(instance);
    }
    Ok(json!({
        "ok": true, "library": library, "cell": cell, "view": view_name,
        "cell_bbox_um": cell_bbox, "instances": rows
    }))
}

pub(crate) fn extract_pins(
    ssh: Option<&str>,
    project: Option<&str>,
    args: ExtractPinsArgs,
) -> BridgeResult<Value> {
    let view = [
        args.library,
        args.cell,
        args.view.unwrap_or_else(|| "layout".into()),
    ];
    validate_cellview(Some(&view))?;
    let timeout = args.timeout_secs.unwrap_or(60);
    if !(1..=120).contains(&timeout) {
        return Err("timeout_secs must be between 1 and 120".into());
    }
    let project = project
        .filter(|path| !path.trim().is_empty())
        .ok_or("Pin extraction requires a bound project")?;
    with_project_ciw(
        ssh,
        Some(project),
        None,
        false,
        timeout,
        timeout,
        |target, _, session, _| {
            with_authenticated_ciw(target, session, |eval| {
                let data = eval(&extract_pins_skill(&view, args.include_pcell_parameters))?;
                decode_pins(&data, &view, args.include_pcell_parameters)
            })
        },
    )
}

fn skill_names(names: &[String]) -> String {
    names
        .iter()
        .map(|name| skill_string(name))
        .collect::<Vec<_>>()
        .join(" ")
}

const OA_SNAPSHOT: &str = r#"
list(
  list(readCv~>libName readCv~>cellName readCv~>viewName
    mapcar(lambda((inst) list(inst~>name inst~>libName inst~>cellName)) readCv~>instances)
    mapcar(lambda((term) term~>name) readCv~>terminals))
  length(readCv~>shapes) length(readCv~>instances) instanceData)
"#;

fn copy_cellview_skill(src: &[String], dst: &[String], overwrite: bool) -> String {
    let src_names = skill_names(src);
    let dst_names = skill_names(dst);
    let src_lib = skill_string(&src[0]);
    let dst_lib = skill_string(&dst[0]);
    let same_cellview = if src[1..] == dst[1..] { "t" } else { "nil" };
    let overwrite = if overwrite { "t" } else { "nil" };
    format!(
        r#"
let((srcCv oldDst dstCv readCv instanceData srcPath dstPath)
  unwindProtect(
    progn(
      srcPath=ddGetObj({src_lib})~>readPath
      dstPath=ddGetObj({dst_lib})~>readPath
      unless(srcPath && dstPath error("Source or destination library is missing"))
      when({same_cellview} && simplifyFilename(srcPath)==simplifyFilename(dstPath)
        error("Source and destination resolve to the same cellview"))
      srcCv=dbOpenCellViewByType({src_names} nil "r")
      unless(srcCv && (srcCv~>shapes || srcCv~>instances)
        error("Source cellview is missing or empty"))
      when(dbIsCellViewModified(srcCv) error("Source cellview has unsaved changes"))
      oldDst=dbFindOpenCellViewByName({dst_names})
      when(oldDst
        unless({overwrite} && oldDst!=srcCv && !dbIsCellViewModified(oldDst)
          error("Destination is open or has unsaved changes"))
        unless(dbPurge(oldDst) error("Could not close the open destination")))
      dstCv=dbCopyCellView(srcCv {dst_names} nil nil {overwrite})
      unless(dstCv && dstCv!=srcCv error("Could not copy cellview; check destination and overwrite"))
      unless(dbSave(dstCv) error("Could not save destination"))
      dbClose(dstCv)
      dstCv=nil
      readCv=dbOpenCellViewByType({dst_names} nil "r")
      unless(readCv && (readCv~>shapes || readCv~>instances)
        error("Copied cellview is missing or empty on readback"))
      {OA_SNAPSHOT})
    progn(
      when(readCv dbClose(readCv))
      when(dstCv && dstCv!=srcCv dbClose(dstCv))
      when(srcCv dbClose(srcCv)))))
"#
    )
}

fn set_instance_params_skill(
    view: &[String],
    instance: &str,
    params: &BTreeMap<String, String>,
) -> String {
    let names = skill_names(view);
    let instance = skill_string(instance);
    let values = params
        .iter()
        .map(|(key, value)| format!("list({} {})", skill_string(key), skill_string(value)))
        .collect::<Vec<_>>()
        .join(" ");
    let update =
        include_str!("bridge/set_instance_params.il").replace("IC_AGENT_OA_READBACK", OA_SNAPSHOT);
    format!(
        r#"
let((cv readCv oldCv instName requested instanceData targetNames)
  targetNames=list({names})
  instName={instance}
  requested=list({values})
  unwindProtect(
    progn(
      oldCv=dbFindOpenCellViewByName({names})
      when(oldCv && (oldCv~>mode!="r" || dbIsCellViewModified(oldCv))
        error("Target is already open for editing"))
      readCv=dbOpenCellViewByType({names} nil "r")
      unless(readCv && dbFindAnyInstByName(readCv instName)
        error("Target cellview or instance does not exist"))
      dbClose(readCv)
      readCv=nil
      cv=dbOpenCellViewByType({names} nil "a")
      unless(cv && cv~>mode=="a" error("Could not open cellview for editing"))
      {update})
    progn(
      when(readCv dbClose(readCv))
      when(cv
        when(cv~>mode=="a" dbReopen(cv "r"))
        dbClose(cv)))))
"#
    )
}

fn property_map(value: &Value) -> BridgeResult<Value> {
    let mut properties = serde_json::Map::new();
    for row in oa_list(value)? {
        let Some([Value::String(name), Value::String(value)]) = row.as_array().map(Vec::as_slice)
        else {
            return Err("Malformed property in OA readback".into());
        };
        properties.insert(name.clone(), json!(value));
    }
    Ok(Value::Object(properties))
}

fn mutate_cellview(
    ssh: Option<&str>,
    project: Option<&str>,
    code: &str,
    view: &[String],
    instance: Option<&str>,
    timeout_secs: Option<u64>,
) -> BridgeResult<Value> {
    let mut answer = eval_skill(ssh, project, code, None, false, timeout_secs.unwrap_or(60))?;
    if answer["ok"] != true {
        return Ok(answer);
    }
    let result = answer
        .as_object_mut()
        .expect("Bridge receipt")
        .remove("result");
    let raw = result
        .as_ref()
        .and_then(Value::as_str)
        .ok_or("Missing OA readback")?;
    let values = skill_list(raw.as_bytes())?;
    let [cellview, shapes, instances, instance_data] = values.as_slice() else {
        return Err("Incomplete OA mutation readback".into());
    };
    let mut verified = decode_cellview(oa_list(cellview)?, view)?;
    let shapes = shapes.as_u64().ok_or("Missing OA shape count")?;
    let count = instances.as_u64().ok_or("Missing OA instance count")?;
    if shapes == 0 && count == 0 || verified["instances"].as_array().unwrap().len() as u64 != count
    {
        return Err("Empty or inconsistent OA mutation readback".into());
    }
    verified["shape_count"] = json!(shapes);
    verified["instance_count"] = json!(count);
    if let Some(expected) = instance {
        let [name, properties, pcell, bbox] = oa_list(instance_data)? else {
            return Err("Incomplete instance parameter readback".into());
        };
        if name.as_str() != Some(expected) || !bbox.is_string() {
            return Err("Unexpected instance in OA readback".into());
        }
        verified["instance"] = json!({
            "name": name, "parameters": property_map(properties)?,
            "pcell_parameters": property_map(pcell)?, "bbox": bbox
        });
    }
    answer["verification"] = verified;
    Ok(answer)
}

pub(crate) fn copy_cellview(
    ssh: Option<&str>,
    project: Option<&str>,
    args: CopyCellviewArgs,
) -> BridgeResult<Value> {
    let src = [args.src_library, args.src_cell, args.src_view];
    let dst = [args.dst_library, args.dst_cell, args.dst_view];
    validate_cellview(Some(&src))?;
    validate_cellview(Some(&dst))?;
    if src == dst {
        return Err("Source and destination must be different cellviews".into());
    }
    mutate_cellview(
        ssh,
        project,
        &copy_cellview_skill(&src, &dst, args.overwrite),
        &dst,
        None,
        args.timeout_secs,
    )
}

pub(crate) fn set_instance_params(
    ssh: Option<&str>,
    project: Option<&str>,
    args: SetInstanceParamsArgs,
) -> BridgeResult<Value> {
    let view = [args.library, args.cell, args.view];
    validate_cellview(Some(&view))?;
    if args.params.is_empty() {
        return Err("params must be non-empty".into());
    }
    let printable = |s: &str| s.bytes().all(|byte| matches!(byte, 32..=126));
    if args.instance.trim().is_empty()
        || !printable(&args.instance)
        || args
            .params
            .iter()
            .any(|(key, value)| key.trim().is_empty() || !printable(key) || !printable(value))
    {
        return Err("Instance and parameter names must be nonblank, and names and values must contain only printable ASCII".into());
    }
    mutate_cellview(
        ssh,
        project,
        &set_instance_params_skill(&view, &args.instance, &args.params),
        &view,
        Some(&args.instance),
        args.timeout_secs,
    )
}

pub fn eval_skill(
    ssh: Option<&str>,
    project: Option<&str>,
    skill_code: &str,
    verify_cellview: Option<&[String]>,
    start_bridge: bool,
    timeout_secs: u64,
) -> BridgeResult<Value> {
    eval_skill_inner(ssh, project, skill_code, verify_cellview, start_bridge, timeout_secs, false)
}

fn eval_skill_inner(
    ssh: Option<&str>,
    project: Option<&str>,
    skill_code: &str,
    verify_cellview: Option<&[String]>,
    start_bridge: bool,
    timeout_secs: u64,
    capture_output: bool,
) -> BridgeResult<Value> {
    let project = project
        .filter(|path| !path.trim().is_empty())
        .ok_or("SKILL evaluation requires a bound project")?;
    if skill_code.trim().is_empty() || skill_code.len() > 64 * 1024 || skill_code.contains('\0') {
        return Err("skill_code must be nonblank, at most 64 KiB, and contain no NUL bytes".into());
    }
    if !(1..=120).contains(&timeout_secs) {
        return Err("timeout_secs must be between 1 and 120".into());
    }
    validate_cellview(verify_cellview)?;
    with_project_ciw(
        ssh,
        Some(project),
        None,
        start_bridge,
        timeout_secs,
        timeout_secs,
        |target, project, session, started| {
            with_authenticated_ciw(target, session, |eval| {
                let mut answer = ciw_receipt(project, session, started);
                let ciw_pid = session.ciw.to_string();
                let offset = target
                    .host(CIW_LOG_DELTA, &[&ciw_pid, &session.workdir], &[])
                    .ok()
                    .and_then(|output| String::from_utf8(output).ok())
                    .and_then(|output| output.trim().parse::<u64>().ok());
                let log_delta = || {
                    offset
                        .and_then(|offset| {
                            target
                                .host(
                                    CIW_LOG_DELTA,
                                    &[&ciw_pid, &session.workdir, &offset.to_string()],
                                    &[],
                                )
                                .ok()
                        })
                        .unwrap_or_default()
                };
                let output = std::cell::OnceCell::new();
                let capture = || output.get_or_init(log_delta).clone();
                evaluate_and_verify(eval, capture, &mut answer, skill_code, verify_cellview)?;
                if capture_output {
                    answer["ciw_output"] = json!(String::from_utf8_lossy(&capture()));
                }
                Ok(answer)
            })
        },
    )
}

pub fn probe(
    ssh: Option<&str>,
    project: Option<&str>,
    profile: Option<&str>,
    cellview: Option<&[String]>,
    start: bool,
    timeout_secs: u64,
) -> BridgeResult<Value> {
    validate_cellview(cellview)?;
    with_project_ciw(
        ssh,
        project,
        profile,
        start,
        timeout_secs,
        15,
        |target, project, session, started| {
            with_authenticated_ciw(target, session, |eval| {
                let mut answer = ciw_receipt(project, session, started);
                if let Some(view) = cellview {
                    let verification = read_cellview(eval, view)?;
                    for key in ["cellview", "instances", "ports"] {
                        answer[key] = verification[key].clone();
                    }
                }
                Ok(answer)
            })
        },
    )
}

fn with_project_ciw(
    ssh: Option<&str>,
    project: Option<&str>,
    profile: Option<&str>,
    start: bool,
    timeout_secs: u64,
    request_timeout_secs: u64,
    operation: impl FnOnce(&Target<'_>, &Project, &Session, bool) -> BridgeResult<Value>,
) -> BridgeResult<Value> {
    if ssh.is_some_and(|host| {
        host.is_empty() || host.starts_with('-') || host.chars().any(char::is_whitespace)
    }) {
        return Err("Invalid SSH destination for Bridge".into());
    }
    if profile.is_some_and(|name| {
        name.is_empty()
            || name.len() > 64
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    }) {
        return Err("Invalid Bridge profile name".into());
    }
    let project_path = match (project, ssh) {
        (Some(path), _) if !path.is_empty() => path,
        (None, None) => ".",
        _ => return Err("Supply an explicit target project or cds.lib path for SSH Bridge".into()),
    };
    let deadline = Instant::now()
        .checked_add(Duration::from_secs(timeout_secs))
        .ok_or("Invalid Bridge probe timeout")?;
    let target = Target {
        ssh,
        deadline,
        request_timeout_secs,
    };
    let mut project = inspect(&target, project_path, profile)?;
    let mut launch = None;
    loop {
        match project.sessions.as_slice() {
            [session] if session.daemon.is_some() => {
                if launch.as_ref().is_some_and(|(_, setup)| setup != &session.setup) {
                    return Err("Another CIW matched the requested profile during startup".into());
                }
                let mut result = operation(&target, &project, session, launch.is_some())?;
                if let Some((unit, _)) = launch {
                    result["launch_unit"] = json!(unit);
                }
                return Ok(result);
            }
            [_] if !start => return Err("The selected CIW exists but its Bridge daemon is not ready".into()),
            [] if !start => {
                return Err("No eligible CIW matches this project and profile; use explicit Bridge startup or select a task-owned profile".into());
            }
            [] if launch.is_none() => {
                launch = Some(cold_start(&target, &project, profile.unwrap_or_default())?);
            }
            [] | [_] => (),
            _ => return Err("Multiple eligible CIWs match; specify a unique task-owned profile before connecting".into()),
        }
        thread::sleep(Duration::from_millis(350).min(target.remaining()?));
        project = inspect(&target, project_path, profile).map_err(|error| {
            if let Some((unit, _)) = &launch {
                format!("{error}; inspect the CIW launch unit {unit}")
            } else {
                error
            }
        })?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_pin_geometry_from_signed_and_fractional_oa_coordinates() {
        let view = ["lib".into(), "filter".into(), "layout".into()];
        let skill = extract_pins_skill(&view, true);
        assert!(skill.contains(r#"dbOpenCellViewByType("lib" "filter" "layout" "" "r")"#));
        assert!(skill.contains("dbTransformBBox(fig~>bBox inst~>transform)"));
        assert!(skill.contains("inst~>master~>parameters~>value"));
        let data = skill_list(
            br#"("lib" "filter" "layout" (-4 -2 12 12)
                (("MN1" "pdk" "nmos" "MX" (-1.2 3e-1) (-2 0 0 2)
                  (("G" "GT" (-1.5 0.25 -0.5 0.75))) (("w" "float" "3e-06") ("style" "string" "Open")))
                 ("no_pins" "pdk" "marker" "R0" (0 0) (0 0 1 1) nil nil)))"#,
        )
        .unwrap();
        let result = decode_pins(&data, &view, true).unwrap();
        assert_eq!(result["cell_bbox_um"], json!([-4.0, -2.0, 12.0, 12.0]));
        assert_eq!(result["instances"][0]["origin_um"], json!([-1.2, 0.3]));
        assert_eq!(
            result["instances"][0]["pins"][0],
            json!({
                "terminal": "G", "layer": "GT", "center_um": [-1.0, 0.5],
                "bbox_um": [-1.5, 0.25, -0.5, 0.75]
            })
        );
        assert_eq!(result["instances"][1]["pins"], json!([]));
        assert_eq!(
            result["instances"][0]["pcell_parameters"],
            json!({
                "w": {"type": "float", "value": "3e-06"},
                "style": {"type": "string", "value": "Open"}
            })
        );
        assert_eq!(result["instances"][1]["pcell_parameters"], json!({}));
        let without_parameters = decode_pins(&data, &view, false).unwrap();
        assert!(without_parameters["instances"][0]
            .get("pcell_parameters")
            .is_none());
    }

    #[test]
    fn pin_decoder_rejects_mismatched_view_and_invalid_geometry() {
        let view = ["lib".into(), "filter".into(), "layout".into()];
        let invalid = skill_list(br#"("lib" "filter" "layout" (0 1 2) nil)"#).unwrap();
        assert!(
            decode_pins(&invalid, &view, false)
                .unwrap_err()
                .contains("coordinate")
        );
        let wrong = skill_list(br#"("lib" "filter" "schematic" (0 1 2 3) nil)"#).unwrap();
        assert!(
            decode_pins(&wrong, &view, false)
                .unwrap_err()
                .contains("different cellview")
        );
        assert!(skill_list(b"(NaN)").is_err());
    }

    #[test]
    fn structured_oa_actions_validate_before_connecting() {
        let mut copy = json!({
            "src_library": "lib", "src_cell": "base", "src_view": "layout",
            "dst_library": "lib", "dst_cell": "base", "dst_view": "layout",
        });
        let args: CopyCellviewArgs = serde_json::from_value(copy.clone()).unwrap();
        assert!(!args.overwrite);
        assert!(copy_cellview(None, None, args)
            .unwrap_err()
            .contains("different cellviews"));
        copy["extra"] = json!(false);
        assert!(serde_json::from_value::<CopyCellviewArgs>(copy).is_err());

        let mut set = json!({"library": "lib", "cell": "candidate", "view": "layout", "instance": "PM0", "params": {}});
        let args = serde_json::from_value(set.clone()).unwrap();
        assert!(set_instance_params(None, None, args)
            .unwrap_err()
            .contains("non-empty"));
        set["params"] = json!({"w": 560});
        assert!(serde_json::from_value::<SetInstanceParamsArgs>(set.clone()).is_err());
        set["params"] = json!({"w": "560n"});
        set["overwrite"] = json!(true);
        assert!(serde_json::from_value::<SetInstanceParamsArgs>(set).is_err());
    }

    #[test]
    fn structured_oa_skill_uses_typed_instance_and_copy_operations() {
        let src = ["lib".into(), "base".into(), "layout".into()];
        let dst = ["lib".into(), "candidate".into(), "layout".into()];
        let copy = copy_cellview_skill(&src, &dst, true);
        assert!(copy.contains(r#"dbOpenCellViewByType("lib" "base" "layout" nil "r")"#));
        assert!(copy.contains(r#"dbCopyCellView(srcCv "lib" "candidate" "layout" nil nil t)"#));
        assert!(copy.contains("dbIsCellViewModified(oldDst)"));
        assert!(copy.find("dbSave(dstCv)").unwrap() < copy.find("readCv=dbOpen").unwrap());
        assert!(copy_cellview_skill(&src, &dst, false).contains(r#" "layout" nil nil nil)"#));

        let set = set_instance_params_skill(
            &dst,
            "P\"0",
            &BTreeMap::from([
                ("w".into(), "560n".into()),
                ("label".into(), "one\\two".into()),
            ]),
        );
        assert!(set.contains(r#"instName="P\"0""#));
        assert!(set.contains(r#"list("label" "one\\two") list("w" "560n")"#));
        assert!(set.contains("dbReplaceInstParamList(inst params)"));
        assert!(set.contains("instanceData=funcall(verify readCv)"));
        let marker = "IC_AGENT_OA_READBACK";
        assert!(!set.contains(marker));
        let set = set_instance_params_skill(
            &dst,
            "PM0",
            &BTreeMap::from([("label".into(), marker.into())]),
        );
        assert!(set.contains(r#"list("label" "IC_AGENT_OA_READBACK")"#));
    }

    #[test]
    fn oa_lists_decode_names_and_empty_collections() {
        let values =
            skill_list(br#"("lib" "cell" "schematic" (("M<3:0>" "device" "nmos")) nil)"#).unwrap();
        assert_eq!(values[3], json!([["M<3:0>", "device", "nmos"]]));
        assert!(oa_list(&values[4]).unwrap().is_empty());
        assert!(skill_list(br#"("lib" "cell") extra"#).is_err());
        assert!(skill_list(br#"("lib" "cell""#).is_err());
    }

    #[test]
    fn encodes_literal_names_for_skill_and_ssh() {
        assert_eq!(skill_string("a\"b\\c"), r#""a\"b\\c""#);
        assert_eq!(shell_quote("a'b"), r#"'a'"'"'b'"#);
    }

    #[test]
    fn rejects_invalid_skill_inputs_before_transport() {
        let project = Some("/nonexistent");
        for code in ["", " \n\t", "a\0b", &"a".repeat(64 * 1024 + 1)] {
            assert!(eval_skill(None, project, code, None, false, 60)
                .unwrap_err()
                .contains("skill_code"));
        }
        for timeout in [0, 121] {
            assert!(eval_skill(None, project, "nil", None, false, timeout)
                .unwrap_err()
                .contains("timeout_secs"));
        }
        for names in [
            vec!["lib".into()],
            vec!["lib".into(), " ".into(), "layout".into()],
        ] {
            assert!(eval_skill(None, project, "nil", Some(&names), false, 60)
                .unwrap_err()
                .contains("cellview"));
        }
        assert!(eval_skill(None, None, "nil", None, false, 60)
            .unwrap_err()
            .contains("bound project"));
    }

    #[test]
    fn wraps_source_and_decodes_ciw_success_and_error() {
        let code = "printf(\"a\\\\b\")\r\nnil ; comment";
        let wrapper = wrap_skill(code);
        assert!(wrapper
            .contains(r#"errset(evalstring("'(icAgentStart (progn\nprintf(\"a\\\\b\")\nnil ; comment\n) icAgentEnd)") t)"#));
        assert!(!wrapper.contains(['\r', '\n']));
        let view = ["lib".into(), "candidate".into(), "layout".into()];
        let success = |request: &str| {
            if request.contains("errset(evalstring") {
                skill_list(br#"("ok" "nil")"#)
            } else {
                assert!(
                    request.contains(r#"dbOpenCellViewByType("lib" "candidate" "layout" nil "r")"#)
                );
                skill_list(br#"("lib" "candidate" "layout" (("NM0" "pdk" "n12")) ("in"))"#)
            }
        };
        let mut receipt = json!({"ok": true});
        evaluate_and_verify(
            &success,
            || panic!("no CIW log on success"),
            &mut receipt,
            code,
            Some(&view),
        )
        .unwrap();
        assert_eq!(receipt["result"], "nil");
        assert_eq!(receipt["verification"]["instances"][0]["name"], "NM0");
        assert_eq!(receipt["verification"]["ports"], json!(["in"]));

        let failure = |request: &str| {
            assert!(request.contains("errset(evalstring"));
            skill_list(br#"("error" "syntax error")"#)
        };
        let mut receipt = json!({"ok": true});
        evaluate_and_verify(&failure, Vec::new, &mut receipt, code, Some(&view)).unwrap();
        assert_eq!(receipt, json!({"ok": false, "error": "syntax error"}));
    }

    #[test]
    fn includes_inner_ciw_error_in_failed_load_receipt() {
        let failure = |request: &str| {
            assert!(request.contains("errset(eval(cadr(parsed)) t)"));
            skill_list(br#"("error" "load: error while loading candidate.il")"#)
        };
        let log_delta = || {
            br#"\o Loading candidate.il
\e *Error* Unknown PCell parameter lf for mom_2t_ckt
\e *Error* load: error while loading candidate.il
"#
            .to_vec()
        };
        let mut receipt = json!({"ok": true});
        evaluate_and_verify(&failure, log_delta, &mut receipt, r#"load("candidate.il")"#, None)
            .unwrap();
        assert_eq!(receipt["ok"], false);
        assert_eq!(
            receipt["error"],
            "load: error while loading candidate.il\nRecent CIW errors:\n*Error* Unknown PCell parameter lf for mom_2t_ckt\n*Error* load: error while loading candidate.il"
        );
    }

    #[test]
    fn authenticates_local_tcp_responses_and_rejects_tampering() {
        use std::net::TcpListener;

        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let token = b"test-only";
        let server = thread::spawn(move || {
            for tamper in [false, true] {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut payload = Vec::new();
                stream.read_to_end(&mut payload).unwrap();
                let payload: Value = serde_json::from_slice(&payload).unwrap();
                let nonce = payload["nonce"].as_str().unwrap().as_bytes();
                let hello_mac = mac(token, &[b"vb1-hello", b"1", nonce]);
                assert_eq!(payload["mac"], hex(&hello_mac.finalize().into_bytes()));
                let body = br#"{"proto":1,"auth":"on"}"#;
                let signature = mac(token, &[b"vb1-response", nonce, b"\x02", body]);
                stream.write_all(b"\x02").unwrap();
                stream
                    .write_all(hex(&signature.finalize().into_bytes()).as_bytes())
                    .unwrap();
                stream.write_all(body).unwrap();
                if tamper {
                    stream.write_all(b" ").unwrap();
                }
            }
        });
        let target = Target {
            ssh: None,
            deadline: Instant::now() + Duration::from_secs(3),
            request_timeout_secs: 15,
        };
        assert_eq!(
            call(&target, port, token, None, None).unwrap(),
            br#"{"proto":1,"auth":"on"}"#
        );
        assert_eq!(
            call(&target, port, token, None, None).unwrap_err(),
            "Bridge reply authentication failed"
        );
        server.join().unwrap();
    }
}
