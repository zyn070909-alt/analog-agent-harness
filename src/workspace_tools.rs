use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

const READ_LIMIT: usize = 2 * 1024 * 1024;
const SEARCH_LIMIT: usize = 1024 * 1024;
const OUTPUT_LIMIT: usize = 16 * 1024;
// O_NONBLOCK prevents a substituted FIFO from blocking an open.
#[cfg(not(target_os = "macos"))]
const O_NONBLOCK: i32 = 0o4000;
#[cfg(target_os = "macos")]
const O_NONBLOCK: i32 = 4;
static NEXT_TEMP_FILE: AtomicU64 = AtomicU64::new(0);

type Result<T> = std::result::Result<T, String>;

pub(super) struct Workspace {
    root: PathBuf,
}

impl Workspace {
    pub(super) fn new(ssh: Option<&str>, project: Option<&str>) -> Result<Self> {
        if ssh.is_some() {
            return Err("Workspace tools are available only for local sessions.".into());
        }
        let project = project.ok_or("Workspace tools require a bound local project.")?;
        let root = fs::canonicalize(project)
            .map_err(|error| format!("Cannot resolve the bound project: {error}"))?;
        if !root.is_dir() {
            return Err("The bound project must be a directory.".into());
        }
        Ok(Self { root })
    }

    fn project_path(&self, path: &str) -> Result<PathBuf> {
        let path = self.root.join(path);
        if path.components().any(|part| part == Component::ParentDir) {
            return Err("Parent traversal is forbidden in workspace paths.".into());
        }
        self.inside(&path)?;
        Ok(path)
    }

    fn inside<'a>(&self, path: &'a Path) -> Result<&'a Path> {
        path.strip_prefix(&self.root)
            .map_err(|_| "Path is outside the bound project.".into())
    }

    fn open(&self, path: &Path, directory: bool) -> Result<File> {
        let resolved = fs::canonicalize(path).map_err(io_error)?;
        self.inside(&resolved)?;
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(O_NONBLOCK)
            .open(&resolved)
            .map_err(io_error)?;
        // Verify the opened object before reading from it or using it as a directory.
        self.inside(&opened_path(&file).map_err(io_error)?)?;
        let metadata = file.metadata().map_err(io_error)?;
        if directory && metadata.is_dir() || !directory && metadata.is_file() {
            Ok(file)
        } else if directory {
            Err("Expected a directory.".into())
        } else {
            Err("Expected a regular file.".into())
        }
    }

    pub(super) fn list_dir(&self, path: &str, max_entries: usize) -> Result<Value> {
        let path = self.project_path(path)?;
        let dir = self.open(&path, true)?;
        let mut entries = BTreeMap::new();
        let mut truncated = false;
        for entry in fs::read_dir(fd_path(&dir)).map_err(io_error)? {
            let entry = entry.map_err(io_error)?;
            let name = entry.file_name();
            let metadata = fs::symlink_metadata(entry.path()).map_err(io_error)?;
            let kind = if metadata.is_symlink() {
                "symlink"
            } else if metadata.is_dir() {
                "dir"
            } else if metadata.is_file() {
                "file"
            } else {
                continue;
            };
            let value = json!({"name": name.to_string_lossy(), "kind": kind,
                "size_bytes": metadata.len()});
            entries.insert(name, value);
            if entries.len() > max_entries {
                entries.pop_last();
                truncated = true;
            }
        }
        Ok(
            json!({"path": self.inside(&path)?, "entries": entries.into_values().collect::<Vec<_>>(),
            "truncated": truncated}),
        )
    }

    pub(super) fn read_text_file(&self, path: &str) -> Result<String> {
        read_text(self.open(&self.project_path(path)?, false)?, READ_LIMIT)
    }

    pub(super) fn read_pdf_text(&self, path: &str) -> Result<String> {
        let pdf = self.open(&self.project_path(path)?, false)?;
        let mut child = Command::new("pdftotext")
            .args(["-layout", "-enc", "UTF-8", "-", "-"])
            .stdin(Stdio::from(pdf))
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| match error.kind() {
                io::ErrorKind::NotFound => "Install pdftotext or supply paper_text.".into(),
                _ => format!("Cannot start pdftotext: {error}"),
            })?;
        let mut buffer = Vec::new();
        let read = child
            .stdout
            .take()
            .expect("piped stdout")
            .take((READ_LIMIT + 1) as u64)
            .read_to_end(&mut buffer);
        if read.is_err() || buffer.len() > READ_LIMIT {
            let _ = child.kill();
        }
        let status = child.wait().map_err(io_error)?;
        read.map_err(io_error)?;
        if buffer.len() > READ_LIMIT {
            return Err("Extracted PDF text exceeds the 2 MiB limit.".into());
        }
        if !status.success() {
            return Err("pdftotext failed to extract the PDF.".into());
        }
        String::from_utf8(buffer).map_err(|_| "Extracted PDF text is not valid UTF-8.".into())
    }

    pub(super) fn read_file(&self, path: &str, start: usize, end: usize) -> Result<Value> {
        if start == 0 || end < start {
            return Err(
                "Line ranges must be one-based with end_line at or after start_line.".into(),
            );
        }
        let path = self.project_path(path)?;
        let file = self.open(&path, false)?;
        let content = read_text(file, READ_LIMIT)?;
        let mut total_lines = 0;
        let mut lines = Vec::new();
        for (index, text) in content.lines().enumerate() {
            total_lines = index + 1;
            if (start..=end).contains(&total_lines) {
                lines.push(json!({"line": total_lines, "text": text}));
            }
        }
        Ok(
            json!({"path": self.inside(&path)?, "lines": lines, "total_lines": total_lines,
            "truncated": total_lines > lines.len()}),
        )
    }

    pub(super) fn write_file(&self, path: &str, content: &str, create_dirs: bool) -> Result<Value> {
        let path = self.project_path(path)?;
        let relative = self.inside(&path)?;
        let name = relative.file_name().ok_or("Expected a file path.")?;
        let parent = if create_dirs {
            let mut dir = self.open(&self.root, true)?;
            for component in relative.parent().expect("relative file path has a parent") {
                let next = fd_path(&dir).join(component);
                match fs::create_dir(&next) {
                    Ok(()) => {}
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(io_error(error)),
                }
                dir = self.open(&next, true)?;
            }
            dir
        } else {
            self.open(path.parent().ok_or("Expected a parent directory.")?, true)?
        };
        let dir = fd_path(&parent);
        let target = dir.join(name);
        let permissions = match fs::symlink_metadata(&target) {
            Ok(metadata) if metadata.is_file() => Some(metadata.permissions()),
            Ok(_) => {
                return Err("The write destination must be a regular file or a new path.".into())
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(io_error(error)),
        };
        // Write a sibling and atomically install it. Replacing a directory entry
        // cannot follow a substituted final symlink or truncate a hard link.
        let (temporary, mut file) = loop {
            let nonce = NEXT_TEMP_FILE.fetch_add(1, Ordering::Relaxed);
            let temporary = dir.join(format!(".ic-agent-write-{}-{nonce}", std::process::id()));
            if temporary == target {
                continue;
            }
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&temporary)
            {
                Ok(file) => break (temporary, file),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(io_error(error)),
            }
        };
        let written = (|| {
            file.write_all(content.as_bytes())?;
            if let Some(permissions) = permissions {
                file.set_permissions(permissions)?;
            }
            fs::rename(&temporary, &target)
        })();
        if let Err(error) = written {
            let _ = fs::remove_file(&temporary);
            return Err(io_error(error));
        }
        Ok(json!({"path": relative, "bytes_written": content.len()}))
    }

    pub(super) fn search_files(
        &self,
        query: &str,
        path: &str,
        case_sensitive: bool,
        max_matches: usize,
    ) -> Result<Value> {
        if query.is_empty() {
            return Err("Search query must not be empty.".into());
        }
        let start = self.project_path(path)?;
        let resolved = fs::canonicalize(&start).map_err(io_error)?;
        let relative = self.inside(&resolved)?;
        let mut pending = Vec::new();
        if !skipped(relative) && !skipped(self.inside(&start)?) {
            pending.push(start);
        }
        let folded_query = query.to_lowercase();
        let mut matches = Vec::new();
        let mut truncated = false;
        'search: while let Some(path) = pending.pop() {
            let resolved = match fs::canonicalize(&path) {
                Ok(path) => path,
                Err(_) => continue,
            };
            if self.inside(&resolved).map_or(true, skipped) {
                continue;
            }
            if resolved.is_dir() {
                let Ok(dir) = self.open(&resolved, true) else {
                    continue;
                };
                let Ok(entries) = fs::read_dir(fd_path(&dir)) else {
                    continue;
                };
                let mut children: Vec<_> = entries
                    .filter_map(|entry| {
                        let entry = entry.ok()?;
                        let kind = entry.file_type().ok()?;
                        let name = entry.file_name();
                        (!skipped(Path::new(&name)) && (kind.is_dir() || kind.is_file()))
                            .then(|| path.join(name))
                    })
                    .collect();
                children.sort_unstable_by(|left, right| right.cmp(left));
                pending.extend(children);
                continue;
            }
            let Ok(file) = self.open(&resolved, false) else {
                continue;
            };
            let Ok(content) = read_text(file, SEARCH_LIMIT) else {
                continue;
            };
            for (index, text) in content.lines().enumerate() {
                let found = if case_sensitive {
                    text.contains(query)
                } else {
                    text.to_lowercase().contains(&folded_query)
                };
                if found {
                    if matches.len() == max_matches {
                        truncated = true;
                        break 'search;
                    }
                    matches.push(json!({"path": self.inside(&path)?.to_string_lossy(),
                        "line": index + 1, "text": text}));
                }
            }
        }
        Ok(json!({"matches": matches, "truncated": truncated}))
    }

    pub(super) fn run_shell(&self, command: &str, cwd: &str, timeout: u64) -> Result<Value> {
        if !(1..=120).contains(&timeout) {
            return Err("timeout_secs must be between 1 and 120.".into());
        }
        if command.trim().is_empty() {
            return Err("Shell command must not be empty.".into());
        }
        let dir = self.open(&self.project_path(cwd)?, true)?;
        let (mut stdout, stdout_sink) = Capture::new().map_err(io_error)?;
        let (mut stderr, stderr_sink) = Capture::new().map_err(io_error)?;
        let mut child = Command::new("/usr/bin/timeout")
            .args([
                "--kill-after=1s",
                &timeout.to_string(),
                "/bin/bash",
                "-lc",
                command,
            ])
            .current_dir(fd_path(&dir))
            .env_remove("IC_AGENT_API_KEY")
            .env_remove("IC_AGENT_WEB_TOKEN")
            .stdin(Stdio::null())
            .stdout(stdout_sink)
            .stderr(stderr_sink)
            .spawn()
            .map_err(io_error)?;
        let status = loop {
            let out = stdout.drain();
            let err = stderr.drain();
            if let Some(status) = child.try_wait().map_err(io_error)? {
                // Drain buffered bytes without waiting on descendants that kept a socket open.
                stdout.drain();
                stderr.drain();
                break status;
            }
            if !out && !err {
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        use std::os::unix::process::ExitStatusExt;
        let exit_code = status.code();
        let timed_out = exit_code == Some(124) || status.signal() == Some(9);
        let (stdout, stdout_truncated) = stdout.finish();
        let (stderr, stderr_truncated) = stderr.finish();
        Ok(
            json!({"ok": exit_code == Some(0) && !timed_out, "exit_code": exit_code,
            "timed_out": timed_out, "stdout": stdout, "stderr": stderr,
            "stdout_truncated": stdout_truncated, "stderr_truncated": stderr_truncated}),
        )
    }
}

fn fd_path(file: &File) -> PathBuf {
    PathBuf::from("/proc/self/fd").join(file.as_raw_fd().to_string())
}

#[cfg(not(target_os = "macos"))]
fn opened_path(file: &File) -> io::Result<PathBuf> {
    fs::read_link(fd_path(file))
}

#[cfg(target_os = "macos")]
fn opened_path(file: &File) -> io::Result<PathBuf> {
    use std::ffi::{c_char, CStr, OsStr};
    use std::os::unix::ffi::OsStrExt;

    unsafe extern "C" {
        fn fcntl(fd: i32, command: i32, ...) -> i32;
    }

    const F_GETPATH: i32 = 50;
    const MAXPATHLEN: usize = 1024;
    let mut path = [0 as c_char; MAXPATHLEN];
    // F_GETPATH takes a writable MAXPATHLEN buffer and NUL-terminates the result.
    if unsafe { fcntl(file.as_raw_fd(), F_GETPATH, path.as_mut_ptr()) } == -1 {
        return Err(io::Error::last_os_error());
    }
    let path = unsafe { CStr::from_ptr(path.as_ptr()) };
    Ok(PathBuf::from(OsStr::from_bytes(path.to_bytes())))
}

fn io_error(error: io::Error) -> String {
    error.to_string()
}

fn skipped(path: &Path) -> bool {
    path.iter().any(|part| part == ".git" || part == "target")
}

fn read_text(file: File, limit: usize) -> Result<String> {
    if file.metadata().map_err(io_error)?.len() > limit as u64 {
        return Err(format!(
            "File exceeds the {} MiB limit.",
            limit / SEARCH_LIMIT
        ));
    }
    let mut buffer = Vec::new();
    file.take((limit + 1) as u64)
        .read_to_end(&mut buffer)
        .map_err(io_error)?;
    if buffer.len() > limit {
        return Err(format!(
            "File exceeds the {} MiB limit.",
            limit / SEARCH_LIMIT
        ));
    }
    String::from_utf8(buffer).map_err(|_| "File is not valid UTF-8.".into())
}

struct Capture {
    socket: UnixStream,
    bytes: Vec<u8>,
    truncated: bool,
}

impl Capture {
    fn new() -> io::Result<(Self, Stdio)> {
        let (socket, sink) = UnixStream::pair()?;
        socket.set_nonblocking(true)?;
        Ok((
            Self {
                socket,
                bytes: Vec::new(),
                truncated: false,
            },
            OwnedFd::from(sink).into(),
        ))
    }

    fn drain(&mut self) -> bool {
        let mut buffer = [0; 8192];
        let mut received = false;
        for _ in 0..64 {
            match self.socket.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => {
                    received = true;
                    let keep = count.min((OUTPUT_LIMIT + 4).saturating_sub(self.bytes.len()));
                    self.bytes.extend_from_slice(&buffer[..keep]);
                    self.truncated |= self.bytes.len() > OUTPUT_LIMIT;
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
        received
    }

    fn finish(self) -> (String, bool) {
        let mut output = String::from_utf8_lossy(&self.bytes).into_owned();
        let truncated = self.truncated || output.len() > OUTPUT_LIMIT;
        output.truncate(output.floor_char_boundary(OUTPUT_LIMIT));
        (output, truncated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::time::{Instant, SystemTime, UNIX_EPOCH};

    struct Fixture {
        base: PathBuf,
        root: PathBuf,
        workspace: Workspace,
    }

    impl Fixture {
        fn new() -> Self {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let base = std::env::temp_dir()
                .join(format!("ic-agent-workspace-{}-{now}", std::process::id()));
            let root = base.join("project");
            fs::create_dir(&base).unwrap();
            fs::create_dir(&root).unwrap();
            let workspace = Workspace::new(None, root.to_str()).unwrap();
            Self {
                base,
                root,
                workspace,
            }
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.base).unwrap();
        }
    }

    #[test]
    fn lists_sorted_entries_and_metadata() {
        let fixture = Fixture::new();
        fs::write(fixture.root.join("a.txt"), "abc").unwrap();
        fs::create_dir(fixture.root.join("b")).unwrap();
        symlink("a.txt", fixture.root.join("c")).unwrap();

        let all = fixture.workspace.list_dir(".", 200).unwrap();
        assert_eq!(
            all["entries"][0],
            json!({"name": "a.txt", "kind": "file", "size_bytes": 3})
        );
        assert_eq!(all["entries"][1]["kind"], "dir");
        assert_eq!(all["entries"][2]["kind"], "symlink");
        assert_eq!(all["truncated"], false);
        let limited = fixture.workspace.list_dir(".", 1).unwrap();
        assert_eq!(limited["entries"].as_array().unwrap().len(), 1);
        assert_eq!(limited["truncated"], true);
    }

    #[test]
    fn reads_numbered_utf8_lines_and_checks_limits() {
        let fixture = Fixture::new();
        fs::write(fixture.root.join("text"), "一\r\n二\n三\n").unwrap();
        symlink("text", fixture.root.join("alias")).unwrap();
        let result = fixture.workspace.read_file("alias", 2, 3).unwrap();
        assert_eq!(
            result["lines"],
            json!([{"line": 2, "text": "二"}, {"line": 3, "text": "三"}])
        );
        assert_eq!(result["total_lines"], 3);
        assert_eq!(result["truncated"], true);
        assert_eq!(
            fixture.workspace.read_file("text", 1, 20).unwrap()["truncated"],
            false
        );
        assert!(fixture.workspace.read_file("text", 0, 3).is_err());
        assert!(fixture.workspace.read_file("text", 2, 1).is_err());

        fs::write(fixture.root.join("binary"), [0xff]).unwrap();
        let large = File::create(fixture.root.join("large")).unwrap();
        large.set_len((READ_LIMIT + 1) as u64).unwrap();
        assert!(fixture
            .workspace
            .read_file("binary", 1, 2)
            .unwrap_err()
            .contains("UTF-8"));
        assert!(fixture
            .workspace
            .read_file("large", 1, 2)
            .unwrap_err()
            .contains("2 MiB"));
    }

    #[test]
    fn writes_utf8_creates_parents_and_replaces_existing_files() {
        let fixture = Fixture::new();
        let workspace = &fixture.workspace;
        assert!(workspace.write_file("one/two/file", "你好", false).is_err());
        let result = workspace.write_file("one/two/file", "你好", true).unwrap();
        assert_eq!(result, json!({"path": "one/two/file", "bytes_written": 6}));
        let file = fixture.root.join("one/two/file");
        let outside = fixture.base.join("outside");
        fs::hard_link(&file, &outside).unwrap();
        workspace.write_file("one/two/file", "new", false).unwrap();
        assert_eq!(fs::read_to_string(file).unwrap(), "new");
        assert_eq!(fs::read_to_string(outside).unwrap(), "你好");
    }

    #[test]
    fn searches_with_case_and_result_limits_and_skips_excluded_files() {
        let fixture = Fixture::new();
        for dir in ["a", ".git", "target"] {
            fs::create_dir(fixture.root.join(dir)).unwrap();
            fs::write(fixture.root.join(dir).join("text"), "Alpha\n").unwrap();
        }
        fs::write(fixture.root.join("b"), "one\nalpha\n").unwrap();
        fs::write(fixture.root.join("binary"), b"Alpha\xff").unwrap();
        let large = File::create(fixture.root.join("large")).unwrap();
        (&large).write_all(b"Alpha\n").unwrap();
        large.set_len((SEARCH_LIMIT + 1) as u64).unwrap();
        symlink(".", fixture.root.join("cycle")).unwrap();

        let result = fixture
            .workspace
            .search_files("alpha", ".", true, 50)
            .unwrap();
        assert_eq!(
            result["matches"],
            json!([{"path": "b", "line": 2, "text": "alpha"}])
        );
        let result = fixture
            .workspace
            .search_files("ALPHA", ".", false, 1)
            .unwrap();
        assert_eq!(
            result["matches"],
            json!([{"path": "a/text", "line": 1, "text": "Alpha"}])
        );
        assert_eq!(result["truncated"], true);
        let result = fixture
            .workspace
            .search_files("alpha", "b", true, 1)
            .unwrap();
        assert_eq!(result["truncated"], false);
        assert_eq!(
            fixture
                .workspace
                .search_files("Alpha", ".git", true, 1)
                .unwrap()["matches"],
            json!([])
        );
    }

    #[test]
    fn all_workspace_paths_reject_traversal_and_escaping_symlinks() {
        let fixture = Fixture::new();
        let outside = fixture.base.join("outside");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("text"), "untouched").unwrap();
        symlink(&outside, fixture.root.join("escape")).unwrap();
        symlink(outside.join("text"), fixture.root.join("escape-file")).unwrap();
        let workspace = &fixture.workspace;
        for dir in ["../outside", "escape", outside.to_str().unwrap()] {
            assert!(workspace.list_dir(dir, 1).is_err());
            assert!(workspace.read_file(&format!("{dir}/text"), 1, 1).is_err());
            assert!(workspace
                .write_file(&format!("{dir}/text"), "written", false)
                .is_err());
            assert!(workspace
                .write_file(&format!("{dir}/new/text"), "written", true)
                .is_err());
            assert!(workspace.search_files("untouched", dir, true, 1).is_err());
            assert!(workspace.run_shell("exit 0", dir, 1).is_err());
        }
        assert!(workspace.read_file("escape-file", 1, 1).is_err());
        assert!(workspace
            .write_file("escape-file", "written", false)
            .is_err());
        assert!(workspace
            .search_files("untouched", "escape-file", true, 1)
            .is_err());
        assert_eq!(
            workspace.search_files("untouched", ".", true, 1).unwrap()["matches"],
            json!([])
        );
        assert_eq!(
            fs::read_to_string(outside.join("text")).unwrap(),
            "untouched"
        );
        assert!(!outside.join("new").exists());
    }

    #[test]
    fn shell_reports_exit_codes_and_uses_the_requested_directory() {
        let fixture = Fixture::new();
        fs::create_dir(fixture.root.join("sub")).unwrap();
        let result = fixture
            .workspace
            .run_shell(
                "pwd -P; printf warning >&2; test -z \"${IC_AGENT_API_KEY+x}\"",
                "sub",
                3,
            )
            .unwrap();
        assert_eq!(result["ok"], true);
        assert_eq!(result["exit_code"], 0);
        assert_eq!(
            result["stdout"].as_str().unwrap().trim_end(),
            fixture.root.join("sub").to_str().unwrap()
        );
        assert_eq!(result["stderr"], "warning");
        let result = fixture.workspace.run_shell("exit 7", ".", 3).unwrap();
        assert_eq!(result["ok"], false);
        assert_eq!(result["exit_code"], 7);
        assert_eq!(result["timed_out"], false);
        assert!(fixture.workspace.run_shell("exit 0", ".", 0).is_err());
        assert!(fixture.workspace.run_shell("exit 0", ".", 121).is_err());
    }

    #[test]
    fn shell_times_out_including_commands_that_ignore_term() {
        let fixture = Fixture::new();
        for command in ["sleep 20", "trap '' TERM; sleep 20"] {
            let start = Instant::now();
            let result = fixture.workspace.run_shell(command, ".", 1).unwrap();
            assert_eq!(result["ok"], false);
            assert_eq!(result["timed_out"], true);
            assert!(start.elapsed() < Duration::from_secs(10));
        }
    }

    #[test]
    fn shell_caps_both_streams_without_splitting_utf8_or_waiting_on_background_jobs() {
        let fixture = Fixture::new();
        let start = Instant::now();
        let result = fixture.workspace.run_shell(
            "printf 'x%06000d' 0; for ((i=0; i<6000; i++)); do printf '字'; done; printf '%020000d' 0 >&2; sleep 8 &",
            ".", 10,
        ).unwrap();
        assert!(start.elapsed() < Duration::from_secs(7));
        assert_eq!(result["ok"], true);
        assert_eq!(result["stdout_truncated"], true);
        assert_eq!(result["stderr_truncated"], true);
        let stdout = result["stdout"].as_str().unwrap();
        assert!(stdout.ends_with('字'));
        assert!((OUTPUT_LIMIT - 2..=OUTPUT_LIMIT).contains(&stdout.len()));
        assert_eq!(result["stderr"].as_str().unwrap().len(), OUTPUT_LIMIT);
    }
}
