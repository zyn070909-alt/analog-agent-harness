use crate::{runtime, skills, Target};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{Cursor, Read};
use std::net::SocketAddr;
use tiny_http::{Header, Method, Request, Response, Server};

const MAX_BODY: usize = 256 * 1024;
type Reply = Response<Cursor<Vec<u8>>>;

pub(crate) fn serve(bind: SocketAddr, defaults: Target) -> Result<(), String> {
    let token = std::env::var("IC_AGENT_WEB_TOKEN")
        .ok()
        .filter(|value| !value.trim().is_empty());
    if !bind.ip().is_loopback() && token.is_none() {
        return Err("non-loopback web binding requires IC_AGENT_WEB_TOKEN".to_owned());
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
    let server = Server::http(bind).map_err(|error| error.to_string())?;
    let addr = server
        .server_addr()
        .to_ip()
        .ok_or("expected a TCP listener")?;
    eprintln!("IC Agent web workbench listening on http://{addr}/");
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for mut request in server.incoming_requests() {
                    let response = route(&mut request, addr, token.as_deref(), &defaults);
                    if let Err(error) = request.respond(response) {
                        eprintln!("ic-agent web response: {error}");
                    }
                }
            });
        }
    });
    Ok(())
}

fn route(request: &mut Request, addr: SocketAddr, token: Option<&str>, defaults: &Target) -> Reply {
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
            return error(403, "Invalid local Host header");
        }
    }
    let path = request
        .url()
        .split('?')
        .next()
        .unwrap_or_default()
        .to_owned();
    if request.method() == &Method::Get {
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
    if let Some(token) = token {
        let supplied =
            header(request, "Authorization").and_then(|value| value.strip_prefix("Bearer "));
        if supplied != Some(token) {
            return error(401, "Enter the workbench access token");
        }
    }
    match (request.method(), path.as_str()) {
        (&Method::Get, "/api/skills") => result(skills::catalog()),
        (&Method::Post, "/api/skills/install" | "/api/skills/remove") => {
            let input = match body::<SkillName>(request) {
                Ok(input) => input,
                Err(response) => return *response,
            };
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
            let project = match input.project.as_deref() {
                Some("") => None,
                Some(project) => Some(project),
                None => defaults.project.as_deref(),
            };
            result(runtime::create(ssh, project).map(|id| json!({"id": id})))
        }
        (&Method::Get, "/api/defaults") => json_reply(
            200,
            json!({"ssh": defaults.ssh, "project": defaults.project, "desktop": desktop()}),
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
            match (request.method(), action) {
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
    let url = reqwest::Url::parse(&std::env::var("IC_AGENT_VNC_URL").ok()?).ok()?;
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
        .as_reader()
        .take((MAX_BODY + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| Box::new(error(400, "Could not read request body")))?;
    if bytes.len() > MAX_BODY {
        return Err(Box::new(error(413, "Request body is too large")));
    }
    serde_json::from_slice(&bytes).map_err(|_| Box::new(error(400, "Invalid JSON body")))
}

fn header<'a>(request: &'a Request, name: &'static str) -> Option<&'a str> {
    request
        .headers()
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
        if let Some(url) = vnc_url() {
            policy.push_str("; frame-src 'self' ");
            policy.push_str(&url.origin().ascii_serialization());
        }
    }

    Response::from_string(body)
        .with_status_code(status)
        .with_header(Header::from_bytes("Content-Type", mime).unwrap())
        .with_header(Header::from_bytes("Cache-Control", "no-store").unwrap())
        .with_header(Header::from_bytes("X-Content-Type-Options", "nosniff").unwrap())
        .with_header(
            Header::from_bytes(
                "Content-Security-Policy",
                policy.as_bytes(),
            )
            .unwrap(),
        )
}
