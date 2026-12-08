# analog-agent-harness

LLM-based agent harness for automated analog circuit design.

## Install IC Agent

Build and install the Rust CLI on a Linux control host. Discovery uses Bash
and GNU coreutils on the execution host. SSH mode uses an existing
non-interactive OpenSSH login.

```bash
cargo install --locked --path .
ic-agent --help
```

### Interactive sessions

Configure an OpenAI-compatible chat-completions endpoint. Set the key in the
process environment if the provider requires authentication. Use a model
that supports tool calls to probe EDA or read OA data.

```bash
export IC_AGENT_BASE_URL=https://model.example/v1
export IC_AGENT_MODEL=your-model
ic-agent --local --project "$PWD"
ic-agent --ssh RFRLSERVER5 --project /path/to/eda/project
```

On UbuntuCC, the local Magpie gateway can route requests through the Windows
Magpie gateway to BUPT DeepSeek. Set these variables in the shell that starts
the CLI, or in the environment of the Web service. Use the same configuration
for both entry points when they should use the same model.

```bash
export IC_AGENT_BASE_URL=http://127.0.0.1:3425/v1
export IC_AGENT_MODEL=windows-magpie/bupt/deepseek-v4.1-flash
```

The base URL and model name belong to the running Harness. Other compatible
providers can be selected by changing those values and supplying
`IC_AGENT_API_KEY` if their endpoint requires it.

Enter a natural-language request and press Enter. For example, ask the agent
to list the available Cadence tools or read the instances and terminals of a
specific library, cell and view. Use `/sessions`, `/history`,
`/observation SEQUENCE`, `/resume ID` and `/exit` in a chat. The corresponding
standalone read and resume commands are available after restarting the CLI.

```bash
ic-agent sessions
ic-agent history SESSION_ID
ic-agent observation SESSION_ID 1
ic-agent --resume SESSION_ID
```

CLI and Web share the session directory. It defaults to
`${XDG_STATE_HOME:-$HOME/.local/state}/ic-agent/sessions`. Set
`IC_AGENT_STATE_DIR` to the same absolute directory in both processes to
share a custom store. Tool observations use one-based sequence numbers.
`IC_AGENT_API_KEY` is only needed for endpoints requiring a key.

### Skills

Open **技能市场** in the workbench, or use the CLI to manage skills. Both
entry points share the installation state. Changes apply on the next model
request, including in a session that is already open.

```bash
ic-agent skills list
ic-agent skills install basic-opamp
ic-agent skills install /absolute/path/to/my-skill
ic-agent skills remove my-skill
```

To import a custom skill, put its instructions in a `SKILL.md` with YAML
frontmatter containing `name` and `description`. Import copies the instruction
file. The built-in `basic-opamp` skill also enables the Rust `design_opamp`
tool. Bind a writable project that maps the SMIC55LLRF PDK and has Spectre
available, then ask the agent to design a basic CMOS op amp and report the
DC operating point and open-loop AC response.

To also deliver a native Virtuoso schematic, ask for it in the same request.
The skill calls `design_opamp({"native_oa":true})` on the bound project and
requires a running Harness-owned CIW bound to its library table. The receipt
includes the Spectre run directory, the new OA library/cell/view, Check/Save
results, and the device, terminal, and sizing checks after a read-only reopen.
For example, enter this in the CLI or the Web workbench:

> 在当前工程设计一个基础 CMOS 运放，运行 Spectre DC 和差模开环 AC，
> 保存原生 Virtuoso 原理图，重新打开核对器件连接和尺寸，并给出同轮结果路径。

### Environment and Virtuoso Bridge probes

```bash
ic-agent sniff --local --project "$PWD"
ic-agent sniff --ssh RFRLSERVER5 --project /path/to/eda/project \
  --root /opt/cadence --root "/opt/Other EDA" --timeout 60 --json
ic-agent sniff --ssh RFRLSERVER5 --project /path/to/eda/project \
  --bridge --profile my_bridge_profile --cellview my_lib my_cell schematic --json
```

Paths refer to the selected host. Discovery reports host identity, project
and `cds.lib` status, and available Virtuoso, Spectre and Xrun candidates.
Local discovery defaults to the current directory. SSH discovery without an
explicit project inventories the host; specify a project for a remote Bridge
probe. Each probe has a default timeout of 30 seconds.

With `--bridge`, the probe looks for an eligible CIW and uses the
authenticated daemon. Specify the exact profile to select an existing
registered session. With `--cellview LIBRARY CELL VIEW`, the probe opens the
view read-only and reports the instances and terminals. Add `--start-bridge`
to allow a new CIW to be started on the target if required. Startup requires
a configured Virtuoso and Bridge environment and a working display.

| Exit code | Meaning |
| --- | --- |
| 0 | The requested probes completed. Check individual tool availability in the inventory. |
| 1 | Environment discovery failed. |
| 2 | Invalid command-line arguments. |
| 3 | The Bridge probe failed. Environment findings remain available. |

The JSON output places discovery fields at the top level and the optional
Bridge receipt in `bridge`. The top-level `ok` reflects the command outcome.

### Web workbench

```bash
ic-agent web
```

On the control host, open `http://127.0.0.1:8765/` to create a session or
continue one created by the CLI. The workbench shows persisted messages,
tool calls, full receipts and results. Use **刷新** to read changes made
from another entry point.

For LAN use, export `IC_AGENT_WEB_TOKEN` with a private token, run
`ic-agent web --bind LAN_IP:8765` with the host's IP, and enter the token
in the workbench when prompted. One token grants access to the control
account's sessions and tools. Use a trusted link or a TLS reverse proxy
for the HTTP listener, since plain HTTP transmits the token in cleartext.

## Project records

- [CMOS week-1 implementation and results checkpoint (2026-12-05)](experiments/cmos_week1_2026_12_05/README.md)
- [Current autonomous agent and built-in Virtuoso dispatch](experiments/cmos_week1_2026_12_05/agent/README.md)
- [Baseline results and provenance](experiments/cmos_week1_2026_12_05/results/reported_baseline.json)
- [Reading conclusions and presentation handoff](experiments/cmos_week1_2026_12_05/docs/report_brief.md)

Existing TC2 scripts and learning notes are retained. The CMOS baseline has user-reported LVS/PEX/pre-post simulation evidence, but DRC is not clean. The autonomous-edit prototype has not yet produced a verified successful new candidate. Original laboratory reports, GDS/CDL, extracted netlists, waveform CSV and failed agent sessions are now imported; see the checkpoint README and results/lab_import_audit.json.

### Live chat and Virtuoso view

The workbench refreshes the selected transcript once a second and shows
persisted messages, tool calls, and receipts as each step completes.

To embed a noVNC client on the right, set the following environment
variables for the Web process:

- `IC_AGENT_VNC_URL` is the URL of an authenticated noVNC client.
- `IC_AGENT_VNC_SSH` is the exact SSH alias entered for the associated session.
  Leave it unset for a local session.
- `IC_AGENT_VNC_PROJECT` is the exact project directory entered for that session.

The panel opens for that host and project. The VNC server authenticates
viewers separately. On UbuntuCC, the workbench reverse proxy exposes the
noVNC client and its WebSocket under `/desktop/` on the workbench address.
The demo streams a task-specific Virtuoso schematic window in view-only
mode. Closing that X11 window requires rebinding VNC to another window.
