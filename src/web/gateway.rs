use super::*;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::{
    io::{self, BufRead, BufReader, Write},
    net::{Shutdown, TcpListener, TcpStream},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub(super) struct Auth {
    pub token: Option<String>,
    sessions: Mutex<std::collections::HashMap<String, Instant>>,
}

impl Auth {
    fn matches(&self, supplied: &str) -> bool {
        let Some(key) = &self.token else { return false };
        let sign = |s: &str| {
            let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes()).unwrap();
            mac.update(b"login:");
            mac.update(s.as_bytes());
            mac
        };
        sign(key)
            .verify_slice(&sign(supplied).finalize().into_bytes())
            .is_ok()
    }
    fn authenticated(&self, r: &Request) -> bool {
        self.token.is_none()
            || header(r, "Authorization")
                .and_then(|v| v.strip_prefix("Bearer "))
                .is_some_and(|s| self.matches(s))
            || cookie(r).is_some_and(|s| {
                self.sessions
                    .lock()
                    .unwrap()
                    .get(s)
                    .is_some_and(|until| *until > Instant::now())
            })
    }
    pub fn gate(&self, r: &mut Request, path: &str) -> Option<Reply> {
        let valid = self.authenticated(r);
        let set = |value: &str| {
            json_reply(200, json!({"ok":true})).with_header(
                Header::from_bytes(
                    "Set-Cookie",
                    format!("ic_agent_session={value}; HttpOnly; SameSite=Lax; Path=/"),
                )
                .unwrap(),
            )
        };
        Some(match (&r.method, path) {
            (&Method::Get, "/api/auth/status") => json_reply(
                200,
                json!({"auth_required":self.token.is_some(),"authenticated":valid}),
            ),
            (&Method::Post, "/api/auth/login") => {
                let v = match body::<Value>(r) {
                    Ok(v) => v,
                    Err(e) => return Some(*e),
                };
                if !v["token"].as_str().is_some_and(|s| self.matches(s)) {
                    return Some(error(401, "Invalid token"));
                }
                let mut nonce = [0; 32];
                if std::fs::File::open("/dev/urandom")
                    .and_then(|mut f| f.read_exact(&mut nonce))
                    .is_err()
                {
                    return Some(error(500, "Session creation failed"));
                }
                let mut mac =
                    Hmac::<Sha256>::new_from_slice(self.token.as_ref().unwrap().as_bytes())
                        .unwrap();
                mac.update(b"session:");
                mac.update(&nonce);
                let id = format!("{:x}", mac.finalize().into_bytes());
                let mut sessions = self.sessions.lock().unwrap();
                sessions.retain(|_, until| *until > Instant::now());
                sessions.insert(id.clone(), Instant::now() + Duration::from_secs(43200));
                set(&id)
            }
            (&Method::Post, "/api/auth/logout") => {
                if let Some(id) = cookie(r) {
                    self.sessions.lock().unwrap().remove(id);
                }
                set("; Max-Age=0")
            }
            _ if !valid => error(401, "Enter the workbench access token"),
            _ => return None,
        })
    }
}
fn cookie(r: &Request) -> Option<&str> {
    header(r, "Cookie")?
        .split(';')
        .find_map(|v| v.trim().strip_prefix("ic_agent_session="))
}

pub(super) struct Request {
    pub method: Method,
    pub url: String,
    pub headers: Vec<Header>,
    pub reader: BufReader<TcpStream>,
    pub length: u64,
}
fn parse(socket: &TcpStream) -> Option<Request> {
    let mut reader = BufReader::new(socket.try_clone().ok()?);
    let mut lines = reader.by_ref().take(32768).lines();
    let first = lines.next()?.ok()?;
    let mut parts = first.split_whitespace();
    let method = parts.next()?.parse().ok()?;
    let url = parts.next()?.to_owned();
    if !url.starts_with('/')
        || url.chars().any(char::is_control)
        || !matches!(parts.next()?, "HTTP/1.1" | "HTTP/1.0")
    {
        return None;
    }
    let mut headers = vec![];
    let mut length = None;
    loop {
        let line = lines.next()?.ok()?;
        if line.is_empty() {
            break;
        }
        let h: Header = line.parse().ok()?;
        if h.field.equiv("Transfer-Encoding") {
            return None;
        }
        if h.field.equiv("Content-Length") {
            if length.is_some() {
                return None;
            }
            length = Some(h.value.as_str().parse().ok()?);
        }
        headers.push(h);
    }
    Some(Request {
        method,
        url,
        headers,
        reader,
        length: length.unwrap_or(0),
    })
}

pub(super) fn listen(
    bind: SocketAddr,
    token: Option<String>,
    defaults: Target,
) -> Result<(), String> {
    let listener = TcpListener::bind(bind).map_err(|e| e.to_string())?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    let auth = Arc::new(Auth {
        token,
        sessions: Mutex::default(),
    });
    let defaults = Arc::new(defaults);
    eprintln!("IC Agent web workbench listening on http://{addr}/");
    for socket in listener.incoming() {
        let Ok(socket) = socket else { continue };
        if Arc::strong_count(&auth) > 128 {
            continue;
        }
        let (auth, defaults) = (auth.clone(), defaults.clone());
        std::thread::spawn(move || {
            let _ = socket.set_read_timeout(Some(Duration::from_secs(20)));
            let reply = if let Some(mut r) = parse(&socket) {
                if r.url.starts_with("/novnc/") && valid_host(&r, addr) && auth.authenticated(&r) {
                    return proxy(socket, r);
                }
                route(&mut r, addr, &auth, &defaults)
            } else {
                error(400, "Malformed HTTP request")
            };
            send(socket, reply);
        });
    }
    Ok(())
}
fn send(socket: TcpStream, reply: Reply) {
    let _ = reply.raw_print(socket, tiny_http::HTTPVersion(1, 0), &[], false, None);
}

fn proxy(mut socket: TcpStream, mut r: Request) {
    let (port, path) = r.url[7..].split_once('/').unwrap_or((&r.url[7..], ""));
    let Some(port) = port
        .parse::<u16>()
        .ok()
        .filter(|p| (6080..=6099).contains(p))
    else {
        return send(socket, error(403, "Invalid noVNC port"));
    };
    if r.method != Method::Get || r.length != 0 {
        return send(socket, error(405, "GET required"));
    }
    let ws = header(&r, "Upgrade").is_some_and(|v| v.eq_ignore_ascii_case("websocket"));
    let Ok(mut upstream) = TcpStream::connect(("127.0.0.1", port)) else {
        return send(socket, error(502, "noVNC unavailable"));
    };
    let mut head = format!("GET /{path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n");
    if ws {
        if let Some(origin) = header(&r, "Origin") {
            if !header(&r, "Host").is_some_and(|host| {
                origin == format!("http://{host}") || origin == format!("https://{host}")
            }) {
                return send(socket, error(403, "Invalid origin"));
            }
        }
        head.push_str("Connection: Upgrade\r\nUpgrade: websocket\r\n");
        for name in [
            "Sec-WebSocket-Key",
            "Sec-WebSocket-Version",
            "Sec-WebSocket-Protocol",
        ] {
            if let Some(value) = header(&r, name) {
                if value.chars().any(char::is_control) {
                    return send(socket, error(400, "Invalid header"));
                }
                head.push_str(&format!("{name}: {value}\r\n"));
            }
        }
    } else {
        head.push_str("Connection: close\r\n")
    }
    if upstream
        .write_all(format!("{head}\r\n").as_bytes())
        .is_err()
    {
        return send(socket, error(502, "noVNC unavailable"));
    }
    if ws {
        let Ok(mut writer) = upstream.try_clone() else {
            return;
        };
        let _ = socket.set_read_timeout(None);
        std::thread::spawn(move || {
            let _ = io::copy(&mut r.reader, &mut writer);
            let _ = writer.shutdown(Shutdown::Both);
        });
    }
    let _ = io::copy(&mut upstream, &mut socket);
    let _ = socket.shutdown(Shutdown::Both);
}
