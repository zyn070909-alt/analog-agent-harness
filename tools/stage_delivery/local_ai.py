#!/usr/bin/env python3
"""Configure a private API key or validate CS extraction without lab simulation."""
import argparse
from contextlib import redirect_stdout
from datetime import datetime, timezone
import getpass
import io
import json
import os
from pathlib import Path
import sys
from types import SimpleNamespace

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / 'tools/paper_repro'))
import paper_repro as core

DEFAULT_CONFIG = Path.home() / '.config/analog-agent-harness/llm_config.json'
CASE = REPO / 'tools/paper_repro/examples/cases/diode_load_cs_4_3_1'


def private_write(path, text):
    descriptor = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(descriptor, 'w', encoding='utf-8') as stream:
        stream.write(text)


def setup(config, model='deepseek-flash', ca_bundle=None):
    config = config.expanduser().resolve()
    if config == REPO or REPO in config.parents:
        raise ValueError('Private configuration must be outside the repository')
    key_path = config.with_name('deepseek.key')
    if config.exists() or key_path.exists():
        raise ValueError('Configuration or key already exists; use another private directory')
    if not sys.stdin.isatty():
        raise ValueError('Run setup in your terminal so key input can stay hidden')
    if ca_bundle and not Path(ca_bundle).is_file():
        raise ValueError('CA bundle not found')
    key = getpass.getpass('DeepSeek API key（输入隐藏，不要粘贴到聊天）: ').strip()
    if not key or any(char.isspace() for char in key):
        raise ValueError('Invalid key input')
    config.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
    private_write(key_path, key + '\n')
    payload = {'endpoint': 'https://api.deepseek.com/chat/completions', 'model': model,
               'api_key_file': str(key_path), 'timeout_s': 120}
    if ca_bundle:
        payload['ca_bundle'] = str(Path(ca_bundle).resolve())
    private_write(config, json.dumps(payload, indent=2) + '\n')
    return config


def validate_local(output, config=None):
    if output.exists():
        raise ValueError('Output already exists; use a new directory')
    output.mkdir(parents=True)
    packet = core.load_json(CASE / 'evidence.json')
    spec = core.load_json(CASE / 'base_spec.json')
    core.validate_evidence_package(packet)
    (output / 'prompt.txt').write_text(core.build_extraction_prompt(packet, spec), encoding='utf-8')
    status = {'created_at': datetime.now(timezone.utc).isoformat(), 'case_id': 'diode_load_cs_4_3_1',
              'simulation': 'NOT_RUN', 'api_attempted': False,
              'scope': 'paper evidence extraction only; laboratory single-point values must be reviewed separately'}
    if config is None:
        status.update(status='NOT_RUN', reason='prepared_only')
    elif not config.expanduser().is_file():
        status.update(status='BLOCKED', reason='private_llm_config_missing')
    else:
        args = SimpleNamespace(task_dir=str(output / 'task'), runs_dir=str(output),
            evidence=str(CASE / 'evidence.json'), spec_template=str(CASE / 'base_spec.json'),
            llm_provider='openai', llm_fixture=None, llm_config=str(config.expanduser().resolve()), llm_timeout_s=120)
        with redirect_stdout(io.StringIO()):
            code = core.extract_task(args)
        ledger = output / 'task/calls.jsonl'
        calls = [json.loads(line) for line in ledger.read_text().splitlines() if line.strip()] if ledger.is_file() else []
        status['api_attempted'] = bool(calls)
        status['calls'] = len(calls)
        status['return_code'] = code
        status['status'] = 'RETURNED_PENDING_REVIEW' if code == 2 and calls and calls[-1].get('success') else 'FAILED'
        # Return status does not certify semantic correctness; rule report and candidate need inspection.
        status['review_required'] = True
    core.write_json(output / 'status.json', status)
    return status


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='command', required=True)
    configure = sub.add_parser('setup')
    configure.add_argument('--config', type=Path, default=DEFAULT_CONFIG)
    configure.add_argument('--model', default='deepseek-flash')
    configure.add_argument('--ca-bundle')
    run = sub.add_parser('check')
    run.add_argument('--output', type=Path, required=True)
    run.add_argument('--config', type=Path, default=DEFAULT_CONFIG)
    run.add_argument('--prepare-only', action='store_true')
    args = parser.parse_args()
    try:
        if args.command == 'setup':
            path = setup(args.config, args.model, args.ca_bundle)
            print(f'已保存本机私有配置：{path}。未调用 API。')
            return 0
        status = validate_local(args.output.expanduser().resolve(), None if args.prepare_only else args.config)
        print(json.dumps(status, ensure_ascii=False))
        return 0 if status['status'] in ('RETURNED_PENDING_REVIEW', 'NOT_RUN') else 2
    except (ValueError, OSError, core.PipelineError) as exc:
        parser.exit(2, str(exc) + '\n')


if __name__ == '__main__':
    raise SystemExit(main())
