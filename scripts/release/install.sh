#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
case ${1:-} in
  '') dest="$HOME/.local/ic-agent" ;;
  --system) dest=/opt/ic-agent-v3 ;;
  *) echo "Usage: $0 [--system]" >&2; exit 2 ;;
esac
install -d "$dest/bin" "$dest/configs"
install -m755 bin/ic-agent "$dest/bin/"
install -m755 start.sh "$dest/"
install -m644 configs/pdk_template.json "$dest/configs/"
install -m644 README_USER.md "$dest/"
cp -R skills "$dest/"
echo "运行 $dest/start.sh"
