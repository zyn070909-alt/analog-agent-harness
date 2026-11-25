# Sanitized Harness v0.2 Evidence

This package contains shareable task summaries only.

- `task_record.json`: sanitized task record and stage/artifact metadata.
- `calls.json`: LLM provider, LLM return code, runner command and return code.
- `run_result.json`: sanitized real run result and comparison.
- `comparison.json`: five-metric baseline comparison.
- `cc_error/diagnosis/`: diagnosis input, action, diff and checkpoint file manifest.

No netlist, PSF, process library, API key, SSH key or full Spectre log is included.
Absolute private paths are replaced with `<REDACTED_PATH>/<basename>`.
