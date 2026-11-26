"""Read the version from a Git checkout or the offline source archive."""
import re
import subprocess
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]


def source_version():
    if (REPO / '.git').exists():
        return subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=REPO, text=True).strip()
    path = REPO / 'SOURCE_COMMIT'
    if path.is_file():
        value = path.read_text(encoding='utf-8').strip()
        if re.fullmatch(r'[0-9a-f]{40}', value):
            return value
    raise ValueError('Source version unavailable; use the Git checkout or the complete offline archive')
