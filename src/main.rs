mod analog_placer;
mod analog_router;
mod bridge;
mod design_ledger;
mod discovery;
mod eda_flow;
mod gnn_constraints;
mod layout_guard;
mod miller;
mod opamp;
mod optimizer;
mod paper_spec;
mod projects;
mod runtime;
mod skills;
mod spectre_tools;
mod tracing_store;
mod web;
mod workspace_tools;

use clap::{Args, Parser, Subcommand};
use serde_json::{json, Value};
use std::io::{self, BufRead, IsTerminal, Write};
use std::net::SocketAddr;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    version,
    about = "Interactive analog IC agent and EDA environment probe"
)]
struct Cli {
    #[command(flatten)]
    target: Target,
    /// Resume an existing session.
    #[arg(long, conflicts_with_all = ["ssh", "local", "project"])]
    resume: Option<String>,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Args, Clone, Default)]
pub(crate) struct Target {
    /// SSH host or OpenSSH configuration alias.
    #[arg(long, global = true, conflicts_with = "local")]
    ssh: Option<String>,
    /// Use the local host (the default).
    #[arg(long, global = true, conflicts_with = "ssh")]
    local: bool,
    /// EDA project directory on the selected host.
    #[arg(long, global = true)]
    project: Option<String>,
}

#[derive(Subcommand)]
enum Command {
    /// Probe installed tools and optionally read a Virtuoso cellview.
    Sniff(Sniff),
    /// List persisted sessions as JSON.
    Sessions,
    /// Display a session's full history as JSON.
    History { id: String },
    /// Display an unabridged tool receipt by its one-based sequence.
    Observation { id: String, sequence: usize },
    /// Manage the local skill catalog and installed packages.
    #[command(subcommand, visible_alias = "skill")]
    Skills(SkillCommand),
    /// Serve the interactive workbench.
    Web {
        /// HTTP listen address. Non-loopback addresses require a token.
        #[arg(long, value_parser = parse_bind, default_value = "127.0.0.1:8765")]
        bind: SocketAddr,
        #[arg(long)]
        auth_token_file: Option<std::path::PathBuf>,
    },
}

#[derive(Subcommand)]
enum SkillCommand {
    /// List bundled and installed skills as JSON.
    List,
    /// Install a bundled skill by name or a local directory containing SKILL.md.
    Install { source: String },
    /// Uninstall a skill by name.
    #[command(visible_alias = "uninstall")]
    Remove { name: String },
}

#[derive(Args)]
struct Sniff {
    /// Additional tool installation root, repeatable.
    #[arg(long, alias = "roots")]
    root: Vec<String>,
    /// Probe the Virtuoso Bridge.
    #[arg(long)]
    bridge: bool,
    /// Select a registered Bridge profile.
    #[arg(long, requires = "bridge")]
    profile: Option<String>,
    /// Allow a new Virtuoso session to start if required.
    #[arg(long, requires = "bridge", alias = "start")]
    start_bridge: bool,
    /// Read the instances and terminals of the specified OA view.
    #[arg(long, requires = "bridge", num_args = 3, value_names = ["LIBRARY", "CELL", "VIEW"])]
    cellview: Option<Vec<String>>,
    /// Timeout per probe, in seconds.
    #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u64).range(1..))]
    timeout: u64,
    /// Write JSON to stdout.
    #[arg(long)]
    json: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.resume.is_some() && cli.command.is_some() {
        eprintln!("ic-agent: --resume applies to interactive chat");
        return ExitCode::from(2);
    }
    let result = match cli.command {
        None => chat(cli.target, cli.resume),
        Some(Command::Sessions) => runtime::sessions().map(|value| print_json(&value)),
        Some(Command::History { id }) => runtime::history(&id).map(|value| print_json(&value)),
        Some(Command::Observation { id, sequence }) => {
            runtime::observation(&id, sequence).map(|value| print_json(&value))
        }
        Some(Command::Skills(command)) => match command {
            SkillCommand::List => skills::catalog(),
            SkillCommand::Install { source } => skills::install(&source),
            SkillCommand::Remove { name } => skills::remove(&name),
        }
        .map(|value| print_json(&value)),
        Some(Command::Web {
            bind,
            auth_token_file,
        }) => web::serve(bind, cli.target, auth_token_file),
        Some(Command::Sniff(args)) => return ExitCode::from(sniff(cli.target, args)),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ic-agent: {error}");
            ExitCode::FAILURE
        }
    }
}

fn print_json(value: &Value) {
    println!("{value:#}");
}

fn sniff(target: Target, args: Sniff) -> u8 {
    let ssh = target.ssh.as_deref();
    let project = target.project.as_deref();
    let (mut result, mut status) = match discovery::discover(ssh, project, &args.root, args.timeout)
    {
        Ok(value) => {
            let status = if value["ok"] == false { 1 } else { 0 };
            (value, status)
        }
        Err(error) => (json!({"ok": false, "error": error}), 1),
    };
    if args.bridge {
        result["bridge"] = if status == 0 {
            match bridge::probe(
                ssh,
                project,
                args.profile.as_deref(),
                args.cellview.as_deref(),
                args.start_bridge,
                args.timeout,
            ) {
                Ok(value) => {
                    if value["ok"] == false {
                        status = 3;
                    }
                    value
                }
                Err(error) => {
                    status = 3;
                    json!({"ok": false, "error": error})
                }
            }
        } else {
            Value::Null
        };
    }
    result["ok"] = json!(status == 0);
    if args.json {
        print_json(&result);
    } else {
        println!(
            "{}",
            match status {
                0 => "Requested probes completed.",
                1 => "Environment discovery failed.",
                _ => "Virtuoso Bridge probe failed.",
            }
        );
        print_probe_summary(&result);
    }
    status
}

fn print_probe_summary(result: &Value) {
    if let Some(host) = result["host"].as_str() {
        println!("Host: {}@{host}", result["user"].as_str().unwrap_or("?"));
    }
    if let Some(path) = result["project"]["path"].as_str() {
        println!("Project: {path}");
    }
    if let Some(tools) = result["tools"].as_object() {
        for (name, tool) in tools {
            println!("{name}:");
            if let Some(candidates) = tool["candidates"].as_array() {
                for candidate in candidates {
                    let path = candidate["path"].as_str().unwrap_or("?");
                    let detail = candidate["version"]
                        .as_str()
                        .or(candidate["error"].as_str());
                    println!("  {path}  {}", detail.unwrap_or(""));
                }
            }
        }
    }
    if let Some(error) = result["error"].as_str() {
        eprintln!("{error}");
    }
    if let Some(diagnostics) = result["diagnostics"].as_array() {
        for diagnostic in diagnostics {
            eprintln!(
                "{}: {}",
                diagnostic["stage"].as_str().unwrap_or("discovery"),
                diagnostic["message"].as_str().unwrap_or("")
            );
        }
    }
    if !result["bridge"].is_null() {
        println!("Virtuoso Bridge");
        print_json(&result["bridge"]);
    }
}

fn chat(target: Target, resume: Option<String>) -> Result<(), String> {
    let mut id = match resume {
        Some(id) => {
            print_json(&runtime::history(&id)?);
            id
        }
        None => runtime::create(target.ssh.as_deref(), target.project.as_deref())?,
    };
    eprintln!("Session {id}");
    eprintln!("Commands: /sessions, /resume ID, /history, /observation SEQUENCE, /exit");
    let stdin = io::stdin();
    let interactive = stdin.is_terminal();
    let mut input = stdin.lock();
    let mut line = String::new();
    loop {
        if interactive {
            print!("ic-agent> ");
            io::stdout().flush().map_err(|error| error.to_string())?;
        }
        line.clear();
        if input
            .read_line(&mut line)
            .map_err(|error| error.to_string())?
            == 0
        {
            break;
        }
        let message = line.trim();
        let result = match message {
            "" => continue,
            "/exit" | "/quit" => break,
            "/sessions" => runtime::sessions().map(|value| print_json(&value)),
            "/history" => runtime::history(&id).map(|value| print_json(&value)),
            "/resume" => runtime::resume(&id).map(|reply| println!("{reply}")),
            _ => match message.strip_prefix("/resume ") {
                Some(next_id) => runtime::history(next_id.trim()).map(|value| {
                    id = next_id.trim().to_owned();
                    print_json(&value);
                    eprintln!("Session {id}");
                }),
                None => match message.strip_prefix("/observation ") {
                    Some(sequence) => sequence
                        .trim()
                        .parse::<usize>()
                        .map_err(|_| "Usage: /observation SEQUENCE".to_owned())
                        .and_then(|sequence| runtime::observation(&id, sequence))
                        .map(|value| print_json(&value)),
                    None => runtime::turn(&id, message).map(|reply| println!("{reply}")),
                },
            },
        };
        if let Err(error) = result {
            if !interactive {
                return Err(error);
            }
            eprintln!("ic-agent: {error}");
        }
    }
    Ok(())
}

fn parse_bind(s: &str) -> Result<SocketAddr, String> {
    s.replacen("localhost:", "127.0.0.1:", 1)
        .parse()
        .map_err(|_| "expected IP:port or localhost:port".into())
}
