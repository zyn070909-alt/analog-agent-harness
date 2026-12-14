#!/usr/bin/env bash
# Run as the project owner in an EDA shell. No daemon or credential discovery.
set -euo pipefail
umask 077
: "${IC_AGENT_MILLER_PROFILE:?absolute path to trusted Miller profile}"
: "${IC_AGENT_BASE_URL:?model endpoint}" "${IC_AGENT_MODEL:?model name}"
: "${DISPLAY:?use the SMIC55 Bridge display}"
bin=${IC_AGENT_BIN:-"$PWD/target/debug/ic-agent"}
project=$(cat "$IC_AGENT_MILLER_PROFILE/project")
[[ "$project" = /* && "$bin" = /* && -x "$bin" && -f "$project/cds.lib" ]]
for input in base.json search.json place.il draw.il source.cdl post.scs run.drc; do
  test -s "$IC_AGENT_MILLER_PROFILE/$input" || { echo "Missing profile file $input" >&2; exit 1; }
done
export IC_AGENT_STATE_DIR=${IC_AGENT_STATE_DIR:-"$HOME/.local/state/ic-agent/miller-web"}
export IC_AGENT_VNC_PROJECT="$project"
cd "$project"
exec "$bin" --project "$project" web --bind "127.0.0.1:${MILLER_PORT:-8767}"
