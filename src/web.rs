use crate::{runtime, skills, Target};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{Cursor, Read};
use std::net::SocketAddr;
use tiny_http::{Header, Method, Response};

mod gateway;
use gateway::{Auth, Request};
const MAX_BODY: usize = 256 * 1024;
type Reply = Response<Cursor<Vec<u8>>>;

pub(crate) fn serve(
    bind: SocketAddr,
    defaults: Target,
    file: Option<std::path::PathBuf>,
) -> Result<(), String> {
    let raw = match file.or_else(|| std::env::var_os("IC_AGENT_WEB_TOKEN_FILE").map(Into::into)) {
        Some(path) => std::fs::read_to_string(&path)
            .map_err(|e| format!("Cannot read {}: {e}", path.display()))?,
        None => std::env::var("IC_AGENT_WEB_TOKEN").unwrap_or_default(),
    };
    let token = Some(raw.trim().to_owned()).filter(|s| !s.is_empty());
    if !bind.ip().is_loopback() && token.is_none() {
        return Err("non-loopback web binding requires --auth-token-file, IC_AGENT_WEB_TOKEN_FILE or IC_AGENT_WEB_TOKEN".to_owned());
    }
    if token
        .as_ref()
        .is_some_and(|value| !value.bytes().all(|byte| byte.is_ascii_graphic()))
    {
        return Err(
            "IC_AGENT_WEB_TOKEN must contain only visible ASCII characters without spaces"
                .to_owned(),
        );
    }
    if let Some(path) = &defaults.project {
        crate::projects::access(true, |r| {
            let p = r.register(
                json!({"name":path,"workspace_root":path,"pdk_kind":"custom"}),
                defaults.ssh.is_some(),
            )?;
            r.change(p["id"].as_str().unwrap(), true)
        })?;
    }
    gateway::listen(bind, token, defaults)
}
fn valid_host(request: &Request, addr: SocketAddr) -> bool {
    if addr.ip().is_loopback() {
        let local_name = format!("localhost:{}", addr.port());
        let local_addr = addr.to_string();
        if !header(request, "Host").is_some_and(|host| {
            host.eq_ignore_ascii_case(&local_name)
                || host == local_addr
                || (addr.port() == 80
                    && (host.eq_ignore_ascii_case("localhost")
                        || local_addr.strip_suffix(":80") == Some(host)))
        }) {
            return false;
        }
    }
    true
}
fn executable(name: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let found = |dir: std::path::PathBuf| {
        dir.join(name)
            .metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    if std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).any(found) {
        return true;
    }
    ["/opt/cadence", "/opt/mentor", "/tools"]
        .iter()
        .any(|base| {
            std::fs::read_dir(base)
                .into_iter()
                .flatten()
                .flatten()
                .any(|entry| {
                    ["bin", "tools/bin"]
                        .iter()
                        .any(|sub| found(entry.path().join(sub)))
                        || (name == "calibre"
                            && std::fs::read_dir(entry.path())
                                .into_iter()
                                .flatten()
                                .flatten()
                                .any(|d| found(d.path().join("bin"))))
                })
        })
}

fn doctor() -> Result<Value, String> {
    let project = crate::projects::access(false, |r| Ok(r.active()))?;
    let config = project
        .as_ref()
        .and_then(|p| std::fs::read(p.config()).ok())
        .is_some_and(|bytes| serde_json::from_slice::<Value>(&bytes).is_ok());
    let bridge = project.is_some_and(|p| p.probe_bridge()["reachable"] == true);
    let key = std::env::var("IC_AGENT_API_KEY").is_ok_and(|s| !s.trim().is_empty())
        || std::env::var_os("HOME")
            .and_then(|h| {
                std::fs::read_to_string(std::path::PathBuf::from(h).join(".config/ic-agent.key"))
                    .ok()
            })
            .is_some_and(|s| !s.trim().is_empty());
    let checks = [
        ("spectre","Spectre",executable("spectre"),"将 Spectre 的 bin 目录加入 PATH 后重新启动。"),
        ("calibre","Calibre",executable("calibre"),"将 Calibre 的 bin 目录加入 PATH 后重新启动。"),
        ("pdk_config","PDK 配置",config,"打开工程并检查 PDK 文件路径和 JSON 格式。"),
        ("virtuoso_bridge","Virtuoso 桥接",bridge,"启动工程的本地桥接并核对端口。"),
        ("model_api_key","模型密钥",key,"设置 IC_AGENT_API_KEY 或写入 ~/.config/ic-agent.key 后重新启动。"),
    ].map(|(id,label,ok,hint)| json!({"id":id,"label":label,"ok":ok,"detail":if ok {"检查通过"} else {"未就绪"},"hint":if ok {""} else {hint}}));
    Ok(json!({"overall_ok":checks.iter().all(|c| c["ok"] == true),"checks":checks}))
}

fn route(request: &mut Request, addr: SocketAddr, auth: &Auth, defaults: &Target) -> Reply {
    if !valid_host(request, addr) {
        return error(403, "Invalid local Host header");
    }
    let path = request.url.split('?').next().unwrap_or_default().to_owned();
    if request.method == Method::Get {
        match path.as_str() {
            "/" => {
                return response(
                    200,
                    "text/html; charset=utf-8",
                    include_str!("static/index.html"),
                )
            }
            "/workbench.js" => {
                return response(
                    200,
                    "text/javascript; charset=utf-8",
                    include_str!("static/workbench.js"),
                );
            }
            "/workbench.css" => {
                return response(
                    200,
                    "text/css; charset=utf-8",
                    include_str!("static/workbench.css"),
                );
            }
            _ => {}
        }
    }
    if let Some(reply) = auth.gate(request, &path) {
        return reply;
    }
    match (&request.method, path.as_str()) {
        (&Method::Get, "/api/doctor") => result(doctor()),
        (&Method::Get, "/api/projects") => result(crate::projects::access(false, |r| Ok(json!(r)))),
        (&Method::Post, "/api/projects") => {
            let v = match body::<Value>(request) {
                Ok(v) => v,
                Err(e) => return *e,
            };
            if v["novnc_url"]
                .as_str()
                .is_some_and(|raw| parse_vnc_url(raw).is_none())
            {
                return error(400, "Invalid noVNC URL");
            }
            match crate::projects::access(true, |r| r.register(v, false)) {
                Ok(p) => json_reply(200, p),
                Err(e) => error(400, &e),
            }
        }
        (&Method::Post, p) if p.starts_with("/api/projects/") && p.ends_with("/open") => result(
            crate::projects::access(true, |r| {
                let response = r.change(p[14..].strip_suffix("/open").unwrap_or(""), true)?;
                Ok((response, r.active().ok_or("Unknown project")?))
            })
            .map(|(mut response, project)| {
                response["bridge"] = project.probe_bridge();
                response
            }),
        ),
        (&Method::Delete, p) if p.starts_with("/api/projects/") => {
            result(crate::projects::access(true, |r| r.change(&p[14..], false)))
        }
        (&Method::Get, "/api/traces") => {
            let query = request.url.split_once('?').map_or("", |(_, q)| q);
            let filter = reqwest::Url::parse(&format!("http://localhost/?{query}"))
                .ok()
                .and_then(|u| {
                    u.query_pairs()
                        .find(|(k, _)| k == "project_id")
                        .map(|(_, v)| v.into_owned())
                });
            result(
                runtime::state_root()
                    .and_then(|root| crate::tracing_store::get(&root, None, filter.as_deref())),
            )
        }
        (&Method::Get, p) if p.starts_with("/api/traces/") => result(
            runtime::state_root()
                .and_then(|root| crate::tracing_store::get(&root, Some(&p[12..]), None)),
        ),
        (&Method::Get, p) if p.starts_with("/api/skills/") => result(skills::detail(&p[12..])),
        (&Method::Get, "/api/skills") => result(skills::catalog()),
        (&Method::Post, "/api/skills/install" | "/api/skills/remove") => {
            let input = match body::<SkillName>(request) {
                Ok(input) => input,
                Err(response) => return *response,
            };
            if let Some(source) = input.path {
                if path == "/api/skills/install" {
                    return result(skills::install(&source));
                }
            }
            if input.name.is_empty()
                || !input
                    .name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
            {
                return error(400, "Enter a skill name without a path");
            }
            let outcome = if path == "/api/skills/install" {
                skills::install_bundled(&input.name)
            } else {
                skills::remove(&input.name)
            };
            match outcome {
                Ok(value) => json_reply(200, value),
                Err(message) => error(400, &message),
            }
        }
        (&Method::Get, "/api/sessions") => result(runtime::sessions()),
        (&Method::Post, "/api/sessions") => {
            let input = match body::<NewSession>(request) {
                Ok(input) => input,
                Err(response) => return *response,
            };
            let ssh = match input.ssh.as_deref() {
                Some("") => None,
                Some(ssh) => Some(ssh),
                None => defaults.ssh.as_deref(),
            };
            let active = match crate::projects::access(false, |r| Ok(r.active())) {
                Ok(p) => p,
                Err(e) => return error(400, &e),
            };
            if let Some(p) = active.filter(|p| {
                input
                    .project
                    .as_deref()
                    .is_none_or(|s| s.is_empty() || s == p.workspace_root)
            }) {
                return result(runtime::create_bound(ssh, p).map(|id| json!({"id":id})));
            }
            let project = match input.project.as_deref() {
                Some("") => None,
                Some(project) => Some(project),
                None => None,
            };
            result(runtime::create(ssh, project).map(|id| json!({"id": id})))
        }
        (&Method::Get, "/api/defaults") => json_reply(
            200,
            json!({"ssh": defaults.ssh, "project": crate::projects::access(false,|r|Ok(r.active().map(|p|p.workspace_root))).unwrap_or_default(), "desktop": desktop()}),
        ),
        _ => {
            let Some(path) = path.strip_prefix("/api/sessions/") else {
                return error(404, "Unknown route");
            };
            let (id, action) = path.split_once('/').unwrap_or((path, ""));
            if id.is_empty()
                || !id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
            {
                return error(400, "Invalid session ID");
            }
            match (&request.method, action) {
                (&Method::Get, "ledger") => result(runtime::state_root().and_then(|root| {
                    crate::design_ledger::run(&root, id, "ledger_read", Value::Null)
                })),
                (&Method::Get, "") => result(runtime::history(id)),
                (&Method::Post, "resume") => {
                    result(runtime::resume(id).map(|reply| json!({"reply": reply})))
                }
                (&Method::Post, "messages") => {
                    let input = match body::<NewMessage>(request) {
                        Ok(input) => input,
                        Err(response) => return *response,
                    };
                    if input.message.trim().is_empty() {
                        return error(400, "Enter a message");
                    }
                    result(runtime::turn(id, &input.message).map(|reply| json!({"reply": reply})))
                }
                (&Method::Get, action) if action.starts_with("observations/") => {
                    match action["observations/".len()..].parse::<usize>() {
                        Ok(sequence) if sequence > 0 => result(runtime::observation(id, sequence)),
                        _ => error(400, "Invalid receipt sequence"),
                    }
                }
                _ => error(404, "Unknown route"),
            }
        }
    }
}

fn vnc_url() -> Option<reqwest::Url> {
    parse_vnc_url(&std::env::var("IC_AGENT_VNC_URL").ok()?)
}

fn parse_vnc_url(raw: &str) -> Option<reqwest::Url> {
    let url = reqwest::Url::parse(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    Some(url)
}

fn desktop() -> Option<Value> {
    let url = vnc_url()?;
    Some(json!({
        "url": url.as_str(),
        "ssh": std::env::var("IC_AGENT_VNC_SSH").ok().filter(|value| !value.is_empty()),
        "project": std::env::var("IC_AGENT_VNC_PROJECT").ok().filter(|value| !value.is_empty())?,
    }))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SkillName {
    path: Option<String>,
    #[serde(default, alias = "id")]
    name: String,
}

#[derive(Deserialize)]
struct NewSession {
    ssh: Option<String>,
    project: Option<String>,
}

#[derive(Deserialize)]
struct NewMessage {
    message: String,
}

fn body<T: for<'de> Deserialize<'de>>(request: &mut Request) -> Result<T, Box<Reply>> {
    if !header(request, "Content-Type")
        .and_then(|value| value.split(';').next())
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json"))
    {
        return Err(Box::new(error(415, "Send application/json")));
    }
    let mut bytes = Vec::new();
    request
        .reader
        .by_ref()
        .take(request.length.min((MAX_BODY + 1) as u64))
        .read_to_end(&mut bytes)
        .map_err(|_| Box::new(error(400, "Could not read request body")))?;
    if bytes.len() > MAX_BODY {
        return Err(Box::new(error(413, "Request body is too large")));
    }
    serde_json::from_slice(&bytes).map_err(|_| Box::new(error(400, "Invalid JSON body")))
}

fn header<'a>(request: &'a Request, name: &'static str) -> Option<&'a str> {
    request
        .headers
        .iter()
        .find(|header| header.field.equiv(name))
        .map(|header| header.value.as_str())
}

fn result(value: Result<Value, String>) -> Reply {
    match value {
        Ok(value) => json_reply(200, value),
        Err(message) => error(500, &message),
    }
}

fn error(status: u16, message: &str) -> Reply {
    json_reply(status, json!({"error": message}))
}

fn json_reply(status: u16, value: Value) -> Reply {
    response(
        status,
        "application/json; charset=utf-8",
        &value.to_string(),
    )
}

fn response(status: u16, mime: &str, body: &str) -> Reply {
    let mut policy =
        "default-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"
            .to_owned();
    if mime == "text/html; charset=utf-8" {
        let origins = crate::projects::access(false, |registry| {
            Ok(registry
                .projects
                .iter()
                .filter_map(|p| parse_vnc_url(p.novnc_url.as_deref()?))
                .chain(vnc_url())
                .map(|url| url.origin().ascii_serialization())
                .collect::<std::collections::BTreeSet<_>>())
        })
        .unwrap_or_default();
        policy.push_str("; frame-src 'self'");
        for origin in origins {
            policy.push(' ');
            policy.push_str(&origin);
        }
    }

    Response::from_string(body)
        .with_status_code(status)
        .with_header(Header::from_bytes("Content-Type", mime).unwrap())
        .with_header(Header::from_bytes("Cache-Control", "no-store").unwrap())
        .with_header(Header::from_bytes("X-Content-Type-Options", "nosniff").unwrap())
        .with_header(Header::from_bytes("Content-Security-Policy", policy.as_bytes()).unwrap())
}
