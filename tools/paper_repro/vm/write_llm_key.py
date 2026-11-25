#!/usr/bin/env python3
"""Securely write one API key line to a permission-restricted local file."""

import argparse
import getpass
import os
import re
from pathlib import Path


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True)
    args = parser.parse_args()
    value = getpass.getpass("DeepSeek API key (input hidden): ").strip()
    if not re.fullmatch(r"sk-[A-Za-z0-9]+", value) or len(value) < 20:
        raise SystemExit("invalid key format; expected one sk-... token with no spaces or commands")
    output = Path(args.output).expanduser().resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(value, encoding="utf-8")
    os.chmod(output, 0o600)
    print("API key written to %s" % output)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())