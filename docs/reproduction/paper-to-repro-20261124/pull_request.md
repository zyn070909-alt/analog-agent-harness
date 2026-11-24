# feat: add paper evidence to reproduction workflow

## Summary

- Add `tools/paper_repro` pipeline:
  - evidence package validation
  - real LLM structured extraction
  - rule validation for evidence, units, completeness and conflicts
  - candidate specification generation
  - hash-bound human confirmation and continuation
  - task-local template-builder invocation
  - task state, commands, return codes and artifact hashes
  - final Markdown report
- Reuse `tools/repro/repro_cli.py` for execution isolation, measurement and comparison.
- Add explicit regression mode that keeps `baseline_suitability_confirmed=false` and reports `design_suitability_status=needs_review`.
- Use inline AC curves when present and only invoke external PSF export when needed.
- Add desensitized example evidence, base spec, LLM fixture, template builder and runner.
- Add field-source table, template interface, fallback lab-template adapter and VM deployment scripts.
- Add real Spectre integration report with hashes and comparison evidence.
- Normalize all confirmed dimensions to SI values before writing the netlist; add regression coverage for `24.8 um` -> `2.48e-05 m`.
- Add reviewable LLM invocation records and sanitized real-integration evidence attachments.

## Does not change

- Existing regression reference values in `docs/reproduction/tc2-stage-20261123`.
- Default strict behavior of reproduction specification validation.
- Existing harness LLM action loop.
- Any laboratory model, netlist or secret.

## Local verification

```text
tools/paper_repro: 15/15 PASS
tools/repro:       17/17 PASS
harness:            9/9 PASS
```

Local real-LLM extraction:

```text
provider: codex exec
return code: 0
fields: 13
missing: 0
invalid: 0
unresolved conflicts: 0
```

VM real Spectre integration:

```text
builder: paper-repro-fallback-template-builder
template: tc2_stage_existing_template@2026-11-23
real_spectre: true
runner return code: 0
metrics: ok
comparison: PASS
design suitability: needs_review
evidence bundle SHA256: 2e1204d637764f165d2cf74fae293bb140d683c21bd15b79a25fe4c24b744a77

dimension SI regression: PASS
```

## Known blockers

- Formal Ye Liu template builder is not delivered; the VM integration used the approved fallback adapter over the existing `dense_integration_1123` template.
- Confirmation is explicitly `LOCAL-TEST-ONLY`, not a real human approval.
- M8, M10, scale and input-amplitude tolerance remain `needs_review`.
- Ye Liu review of the specification and template is pending.
- PR #4 is open and awaiting review/merge.

## Rollback

- Local baseline tag: `baseline-3becf96`
- Immutable rollback archive retained outside the repository at `11.24/.rollback/`.