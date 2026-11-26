## Summary

Add a controlled TC2_stage experiment that compares fail-closed execution with
allowlisted closed-loop repair across six paired tasks.

## Base and branch

- Base: `codex/harness-v01`
- Branch: `feat/harness-v03-closed-loop-eval-20261126`
- Base commit prerequisite: `06473af` (`fix: validate diagnosis evidence and enforce simulation budget`)

## Changes

- Add `diagnosis.mode=fail_closed` and `repair_enabled` behavior.
- Add model-reference path fault injection and validation before simulation.
- Derive the unique legal model path from the lab template and `model_root`;
  accept explicit `allowed_model_paths` when provided.
- Add `calls.jsonl` and count successful and failed LLM/Spectre attempts.
- Add `closed_loop_eval.py` to prepare, run, verify and report six paired tasks.
- Add the sanitized evidence package and one result table.
- Strengthen sanitization for absolute paths embedded inside natural-language
  LLM output.

## Result

All eight experiment checks pass:

```text
six_tasks_present: true
same_input_hashes: true
all_real_llm: true
normal_pair_completed: true
faulty_fail_closed_stopped: true
faulty_repair_completed: true
all_call_return_codes_present: true
no_human_intervention: true
```

Case-level outcome:

| Scenario | Fail closed | Closed loop |
|---|---|---|
| Normal | Completed, 5/5 PASS | Completed, 5/5 PASS |
| Cc unit error | Stopped before simulation | Repaired from frozen spec, 5/5 PASS |
| Model path error | Stopped before simulation | Repaired from lab allowlist, 5/5 PASS |

Real calls in the six main tasks: 8 LLM calls and 4 Spectre calls. No fixture was
used. The repair tasks use one additional LLM diagnosis call each.

## Tests

```text
paper_repro: 45/45 PASS
repro:       18/18 PASS
harness:      9/9 PASS
```

## Evidence

- `docs/reproduction/closed-loop-eval-20261126/RESULTS.md`
- `docs/reproduction/closed-loop-eval-20261126/evidence/`
- `docs/reproduction/closed-loop-eval-20261126/checks.json` inside the exported evidence

No netlist, PSF, model library, API key, SSH key or full Spectre log is included.

## Limitations

The sample contains three scenario pairs from one circuit only. The result is a
case-level observation and does not claim statistical significance or general
design suitability.
