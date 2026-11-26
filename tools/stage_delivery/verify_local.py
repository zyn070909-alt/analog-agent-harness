#!/usr/bin/env python3
"""Run local checks and verify committed evidence hashes, without API or EDA calls."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

REPO = Path(__file__).resolve().parents[2]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    results = {'code_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=REPO, text=True).strip(),
               'scope': 'local tests and archived evidence integrity; no real LLM or Spectre rerun',
               'tests': [], 'hash_manifests': []}
    for directory in ('tools/paper_repro/tests', 'tools/repro/tests', 'harness/tests', 'tools/stage_delivery/tests'):
        result = subprocess.run([sys.executable, '-m', 'unittest', 'discover', '-s', directory], cwd=REPO,
                                text=True, capture_output=True)
        results['tests'].append({'suite': directory, 'return_code': result.returncode,
                                 'output': result.stdout + result.stderr})
    manifests = [
        'docs/reproduction/paper-to-repro-20261124/evidence/SHA256SUMS.txt',
        'docs/reproduction/harness-v0.2-20261125/sanitized-evidence-20261125/SHA256SUMS.txt',
        'docs/reproduction/closed-loop-eval-20261126/evidence/SHA256SUMS.txt',
        'docs/reproduction/diode-load-cs-20261126/review_fix_evidence/SHA256SUMS',
    ]
    for name in manifests:
        path = REPO / name
        rows = []
        for line in path.read_text().splitlines():
            if not line.strip():
                continue
            expected, relative = line.split(None, 1)
            target = path.parent / relative.strip().lstrip('*')
            actual = hashlib.sha256(target.read_bytes()).hexdigest() if target.is_file() else None
            rows.append({'file': relative.strip(), 'pass': actual == expected})
        results['hash_manifests'].append({'manifest': name, 'files': len(rows),
                                          'pass': all(row['pass'] for row in rows),
                                          'failures': [row for row in rows if not row['pass']]})
    results['pass'] = (all(item['return_code'] == 0 for item in results['tests'])
                       and all(item['pass'] for item in results['hash_manifests']))
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(results, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    print(json.dumps({'pass': results['pass'], 'report': str(args.output)}, ensure_ascii=False))
    return 0 if results['pass'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
