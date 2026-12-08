use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};
use std::thread;

const PROBE: &str = include_str!("discovery_probe.sh");
const MARKER: &[u8] = b"\nanalog-harness-discovery-v1\0";
const TOOLS: [&str; 3] = ["virtuoso", "spectre", "xrun"];

/// Inventory Cadence tools on the selected execution host. Input and transport
/// failures return an error. Project and individual tool failures are reported
/// in the inventory so callers can still inspect the execution environment.
pub fn discover(
    ssh: Option<&str>,
    project: Option<&str>,
    roots: &[String],
    timeout_secs: u64,
) -> Result<Value, String> {
    if timeout_secs == 0 {
        return Err("discovery timeout must be positive".into());
    }
    if ssh.is_some_and(|target| {
        target.is_empty()
            || target.starts_with('-')
            || target.chars().any(|c| c.is_control() || c.is_whitespace())
    }) {
        return Err("ssh must be an OpenSSH alias or destination".into());
    }
    let project = project.or(if ssh.is_none() { Some(".") } else { None });
    if project
        .into_iter()
        .chain(roots.iter().map(String::as_str))
        .any(|path| path.is_empty() || path.contains('\0'))
    {
        return Err("project and installation roots must be nonempty paths without NUL".into());
    }
    let mut input = format!(
        "set -- {} {}",
        u8::from(project.is_some()),
        shell_quote(project.unwrap_or_default())
    );
    for root in roots {
        input.push(' ');
        input.push_str(&shell_quote(root));
    }
    input.push('\n');
    input.push_str(PROBE);

    let mut command = Command::new("/usr/bin/timeout");
    command.args(["-k", "1s", &format!("{timeout_secs}s")]);
    let stage = if let Some(target) = ssh {
        command.args([
            "ssh",
            "-T",
            "-o",
            "BatchMode=yes",
            "-o",
            &format!("ConnectTimeout={}", timeout_secs.min(8)),
            "-o",
            "ForwardX11=no",
            "--",
            target,
            &format!("/usr/bin/timeout -k 1s {timeout_secs}s /bin/bash -s"),
        ]);
        "SSH"
    } else {
        command.args(["/bin/bash", "-s"]).env_remove("BASH_ENV");
        "local"
    };
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("{stage} discovery could not start: {error}"))?;
    let mut stdin = child.stdin.take().expect("discovery stdin was piped");
    // Drain stdout and stderr while sending the script. A failed SSH connection
    // may close stdin before it has read anything, so inspect its status first.
    let writer = thread::spawn(move || stdin.write_all(input.as_bytes()));
    let output = child.wait_with_output();
    let written = writer
        .join()
        .map_err(|_| format!("{stage} discovery input writer panicked"))?;
    let output = output.map_err(|error| format!("{stage} discovery could not finish: {error}"))?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stderr: String = stderr.trim().chars().take(4000).collect();
    if !output.status.success() {
        let detail = if matches!(output.status.code(), Some(124 | 137)) {
            "discovery timed out or was killed"
        } else {
            "discovery failed"
        };
        return Err(format!("{stage} {detail} ({}): {stderr}", output.status));
    }
    written.map_err(|error| format!("{stage} discovery could not send probe: {error}"))?;
    let mut result =
        parse_probe(&output.stdout, ssh).map_err(|error| format!("{stage} discovery: {error}"))?;
    if !stderr.is_empty() {
        note(
            &mut result,
            json!({"stage": stage.to_ascii_lowercase(), "message": stderr, "returncode": 0}),
        );
    }
    Ok(result)
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn note(result: &mut Value, diagnostic: Value) {
    result["diagnostics"]
        .as_array_mut()
        .unwrap()
        .push(diagnostic);
}

fn parse_probe(stdout: &[u8], ssh: Option<&str>) -> Result<Value, String> {
    let start = stdout
        .windows(MARKER.len())
        .position(|window| window == MARKER)
        .ok_or("probe response is missing")?;
    let payload = String::from_utf8_lossy(&stdout[start + MARKER.len()..]);
    let mut fields = payload.split('\0');
    let mut next = || fields.next().ok_or("incomplete probe response");
    if next()? != "identity" {
        return Err("probe response is missing host identity".into());
    }
    let mut result = json!({
        "ok": true, "ssh": ssh, "host": next()?, "user": next()?, "cwd": next()?,
        "project": null, "tools": {}, "diagnostics": []
    });
    for tool in TOOLS {
        result["tools"][tool] = json!({"ok": false, "default": null, "candidates": []});
    }
    loop {
        match next()? {
            "end" => break,
            "project" => {
                let path = next()?;
                let cds_lib = next()?;
                let size = next()?;
                let error = next()?;
                let ok = error.is_empty();
                let mut file = json!({"path": cds_lib, "ok": ok});
                if ok {
                    file["size_bytes"] = json!(size
                        .trim()
                        .parse::<u64>()
                        .map_err(|_| "invalid cds.lib size")?);
                }
                result["ok"] = json!(ok);
                result["project"] = json!({"path": path, "ok": ok, "cds_lib": file});
                if !ok {
                    result["project"]["error"] = json!(error);
                    note(
                        &mut result,
                        json!({"stage": "project", "message": error, "path": path}),
                    );
                }
            }
            "root" => {
                let path = next()?;
                let message = next()?;
                note(
                    &mut result,
                    json!({"stage": "root", "message": message, "path": path}),
                );
            }
            "candidate" => {
                let tool = next()?;
                let path = next()?;
                let resolved_path = next()?;
                let source = next()?;
                let selected = next()? == "1";
                let status = next()?
                    .parse::<i32>()
                    .map_err(|_| "invalid version command status")?;
                let output = next()?.trim();
                let version = (status == 0).then(|| parse_version(tool, output)).flatten();
                let mut candidate = json!({
                    "path": path, "resolved_path": resolved_path, "source": source,
                    "path_selected": selected, "returncode": status, "ok": version.is_some(),
                    "version": version, "output": output
                });
                if version.is_none() {
                    let error = match status {
                        0 => "version output was not recognized",
                        124 | 137 => "version command timed out or was killed",
                        _ => "version command failed",
                    };
                    candidate["error"] = json!(error);
                }
                result["tools"][tool]["candidates"]
                    .as_array_mut()
                    .ok_or("unknown tool in probe response")?
                    .push(candidate);
            }
            _ => return Err("unknown record in probe response".into()),
        }
    }
    for tool in TOOLS {
        let status = &mut result["tools"][tool];
        let mut successful = status["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|candidate| candidate["ok"] == true);
        let message = match successful.next() {
            Some(first) if first["source"] == "PATH" || successful.next().is_none() => {
                status["default"] = first.clone();
                status["ok"] = json!(true);
                continue;
            }
            Some(_) => {
                status["ok"] = json!(true);
                "multiple installation candidates require selection"
            }
            None => "no verified executable found",
        };
        note(
            &mut result,
            json!({"stage": "tool", "tool": tool, "message": message}),
        );
    }
    Ok(result)
}

fn parse_version<'a>(tool: &str, output: &'a str) -> Option<&'a str> {
    output.lines().find_map(|line| {
        let mut words = line.split_ascii_whitespace();
        let label = words.next()?;
        if tool == "xrun" {
            let name = words.next()?;
            if !label.eq_ignore_ascii_case("TOOL:")
                || !(name.eq_ignore_ascii_case("xrun")
                    || name
                        .get(..5)
                        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("xrun("))
                        && name.ends_with(')'))
            {
                return None;
            }
        } else if !label.eq_ignore_ascii_case("sub-version") {
            return None;
        }
        words.next()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::{symlink, PermissionsExt};
    use std::path::Path;
    use std::time::{Instant, SystemTime, UNIX_EPOCH};

    #[test]
    fn inventories_launchers_and_project_on_the_execution_host() {
        let fixture = std::env::temp_dir().join(format!(
            "analog-discovery-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&fixture).unwrap();
        struct Cleanup<'a>(&'a Path);
        impl Drop for Cleanup<'_> {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(self.0);
            }
        }
        let _cleanup = Cleanup(&fixture);
        let project = fixture.join("工程 $(exit 7); 'a'\nsecond line\n");
        fs::create_dir(&project).unwrap();
        fs::write(project.join("cds.lib"), "DEFINE example ./example\n").unwrap();
        let root = fixture.join("Cadence 'test' $(exit 9)");
        let entry = root.join("IC231/tools/dfII/bin/virtuoso");
        let launcher = entry.with_file_name("wrapper");
        executable(
            &launcher,
            "[ \"$1\" = '-W' ] && [ \"$PWD\" = '/' ] && [ -z \"${DISPLAY+x}\" ] || exit 4\nprintf 'sub-version IC23.1-64b.ISR6.30\\n'",
        );
        symlink(&launcher, &entry).unwrap();
        let failed_spectre = root.join("SPECTRE211/bin/spectre");
        executable(&failed_spectre, "echo unavailable >&2; exit 19");
        for (install, version) in [("XCELIUM2303", "23.03-s001"), ("XCELIUM2309", "23.09-s007")] {
            executable(
                &root.join(install).join("tools/bin/xrun"),
                &format!("printf 'TOOL:\\txrun(64)\\t{version}\\n'"),
            );
        }
        let result =
            discover(None, project.to_str(), &[root.to_str().unwrap().into()], 20).unwrap();
        assert_eq!(result["ok"], true);
        assert_eq!(result["project"]["path"], project.to_str().unwrap());
        assert_eq!(result["project"]["cds_lib"]["size_bytes"], 25);
        let candidates = |tool: &str| result["tools"][tool]["candidates"].as_array().unwrap();
        let virt = candidates("virtuoso")
            .iter()
            .find(|row| row["path"] == entry.to_str().unwrap())
            .unwrap();
        assert_eq!(virt["resolved_path"], launcher.to_str().unwrap());
        assert_eq!(virt["version"], "IC23.1-64b.ISR6.30");
        assert_eq!(virt["path_selected"], false);
        let spectre = candidates("spectre")
            .iter()
            .find(|row| row["path"] == failed_spectre.to_str().unwrap())
            .unwrap();
        assert_eq!(spectre["returncode"], 19);
        assert_eq!(spectre["output"], "unavailable");
        assert_eq!(spectre["ok"], false);
        assert_eq!(
            candidates("xrun")
                .iter()
                .filter(|row| row["path"]
                    .as_str()
                    .unwrap()
                    .starts_with(root.to_str().unwrap()))
                .map(|row| row["version"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["23.03-s001", "23.09-s007"],
        );
        let invalid = discover(None, Some("/dev/null"), &[], 20).unwrap();
        assert_eq!(invalid["ok"], false);
        assert_eq!(invalid["project"]["cds_lib"]["ok"], false);
        let slow_root = fixture.join("slow");
        executable(
            &slow_root.join("tools/dfII/bin/virtuoso"),
            "/bin/sleep 60 &\nwait",
        );
        let start = Instant::now();
        let err = discover(
            None,
            project.to_str(),
            &[slow_root.to_str().unwrap().into()],
            1,
        )
        .unwrap_err();
        assert!(err.contains("timed out"), "{err}");
        assert!(start.elapsed().as_secs() < 4);
    }

    #[test]
    fn rejects_invalid_input_before_starting_ssh() {
        for target in ["", "-oProxyCommand=sh", "bad host", "bad\0host"] {
            assert!(discover(Some(target), None, &[], 1)
                .unwrap_err()
                .contains("alias"));
        }
        assert!(discover(None, None, &[], 0)
            .unwrap_err()
            .contains("positive"));
        assert!(discover(None, Some("bad\0path"), &[], 1)
            .unwrap_err()
            .contains("without NUL"));
    }

    #[test]
    fn parses_banner_and_prefers_verified_path_entry() {
        let fields = [
            "identity",
            "remote-host",
            "remote-user",
            "/home/remote-user",
            "candidate",
            "virtuoso",
            "/bad/virtuoso",
            "/bad/wrapper",
            "PATH",
            "1",
            "14",
            "error",
            "candidate",
            "virtuoso",
            "/path/virtuoso",
            "/path/wrapper",
            "PATH",
            "0",
            "0",
            "sub-version 23.1",
            "candidate",
            "virtuoso",
            "/opt/virtuoso",
            "/opt/wrapper",
            "installation",
            "0",
            "0",
            "sub-version 6.1.8",
            "candidate",
            "xrun",
            "/opt/a/xrun",
            "/opt/a/xrun",
            "installation",
            "0",
            "0",
            "TOOL: xrun(64) 23.03",
            "candidate",
            "xrun",
            "/opt/b/xrun",
            "/opt/b/xrun",
            "installation",
            "0",
            "0",
            "TOOL: xrun(64) 23.09",
            "end",
            "",
        ];
        let mut stdout = b"remote banner\n".to_vec();
        stdout.extend_from_slice(MARKER);
        stdout.extend_from_slice(fields.join("\0").as_bytes());
        let result = parse_probe(&stdout, Some("alias")).unwrap();
        assert_eq!(result["host"], "remote-host");
        assert_eq!(result["ssh"], "alias");
        assert!(result["project"].is_null());
        assert_eq!(
            result["tools"]["virtuoso"]["default"]["path"],
            "/path/virtuoso"
        );
        assert_eq!(
            result["tools"]["virtuoso"]["candidates"][0]["path_selected"],
            true
        );
        assert_eq!(result["tools"]["xrun"]["ok"], true);
        assert!(result["tools"]["xrun"]["default"].is_null());
        stdout.truncate(stdout.len() - 5);
        assert!(parse_probe(&stdout, Some("alias")).is_err());
    }

    fn executable(path: &Path, script: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}
