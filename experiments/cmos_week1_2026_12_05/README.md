# CMOS week 1 — code and evidence checkpoint, 2026-12-05

This directory records the current implementation and the actual, incomplete experiment status. It does not claim Codex-equivalent maturity or successful autonomous layout modification.

| Directory | Contents |
|---|---|
| `agent/` | Current DeepSeek agent, built-in Virtuoso dispatch, DRC/LVS tools, tests and Mac launcher |
| `tools/` | EDA runner, grid-routing demonstration, geometry audit and historical simulation flow |
| `legacy_patches/` | Earlier truncation/session-repair code; historical, not an installation sequence |
| `results/` | Routing-demo artifacts, local test output, user-reported baseline metrics/status |
| `docs/` | Project handoff, reading conclusions, presentation/rehearsal guidance |

## Verified status and limitations

- The user reported baseline cell `inv_fix_KMHIBp` LVS **CORRECT**, 52 DRC results, successful PEX (43 resistors, 77 capacitors), and pre/post simulation metrics.
- `results/reported_baseline.json` and `reported_metrics.csv` are transcriptions of user terminal output, **not original laboratory reports**. Original reports, waveforms and design files have now been imported under `results/lab/`; see `results/lab_import_audit.json`.
- The current 16 controller tests pass locally using mock model/EDA executables. This verifies tested control logic, not physical-design quality or the real relay.
- Real DeepSeek tool invocation has been demonstrated, but **no successfully verified autonomously modified candidate has been observed**.
- Session `deepseek_ktumwy70` encountered repeated inspection, invalid SKILL calls, lock conflicts and context/runtime limits. Session `deepseek_emddr0d_` stopped after step 13 with exit 127 and a budget limit; its original observation now confirms `bash: python: command not found`.
- Shell execution runs with the user's ordinary account permissions; this prototype has no hard isolation sandbox. Keep it in an authorized project environment.
- `finish_flow_legacy.py` contains known exporter/log-path issues; successful terminal fixes have not been merged into that historical file.

## Local tests

```bash
cd agent
python3 -m unittest -v test_agent.py
```

On the user's Mac, `agent/START_STEP2.command` deploys the current sources and launches a fresh autonomous-edit acceptance task. It needs the existing laboratory project, PDK, Cadence/Calibre installations and wrappers; this repository does not include foundry packages or API keys.

## Collect outstanding laboratory evidence

Run `collect_lab_results.command` on the user's Mac. It creates `~/Downloads/github_lab_results.zip` from known project-owned code/reports and writes a collection manifest. Full foundry decks, model packages, raw model transcripts and database caches are excluded. Failed candidates are retained with their status; collection does not rerun or qualify EDA.

Also provide the previously downloaded `~/Downloads/analog_project_results.zip`. Review its contents before committing; do not commit proprietary rule/model libraries or credentials. Raw report and waveform uploads remain pending until these files are actually received.

## Ownership and references

This is an integration prototype, not a claim to authorship of upstream tools. It references Virtuoso Bridge Lite, VCO Design Studio and oa-git. ALIGN, MAGICAL and SymDetect are reading/selection work, not completed integrations. See `docs/report_brief.md` for links and limitations.

## Laboratory import received

All 169 members of the user-provided `github_lab_results.zip` are preserved under `results/lab/`, and the original ZIP is in `archives/`. SHA-256 manifests and consistency checks are included. This is the collected artifact scope, not a full OA/PDK environment backup. No foundry installation or model library is added.
