#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")" && pwd)
for tool in spectre calibre; do
  if ! command -v "$tool" >/dev/null; then
    for bin in /opt/cadence/*/{bin,tools/bin} /opt/mentor/*/{bin,*/bin} /tools/*/bin; do
      if [[ -x "$bin/$tool" ]]; then export PATH="$bin:$PATH"; break; fi
    done
  fi
  command -v "$tool" || echo "未发现 $tool，请加载 EDA 环境。" >&2
done
umask 077
mkdir -p "$HOME/.config"
token="$HOME/.config/ic-agent.web-token"
if [[ ! -s "$token" ]]; then
  tmp=$(mktemp "$token.XXXXXX")
  od -An -N32 -tx1 /dev/urandom | tr -d ' \n' > "$tmp"
  mv "$tmp" "$token"
fi
chmod 600 "$token"
if [[ -z ${IC_AGENT_API_KEY:-} && -r "$HOME/.config/ic-agent.key" ]]; then
  IC_AGENT_API_KEY=$(<"$HOME/.config/ic-agent.key")
  export IC_AGENT_API_KEY
fi
port=${IC_AGENT_PORT:-8877}
if [[ -t 0 ]]; then
  read -r -p "本机端口 [$port]： " input
  port=${input:-$port}
fi
echo "http://127.0.0.1:$port/  登录令牌文件 $token"
exec "$root/bin/ic-agent" web --bind "127.0.0.1:$port" --auth-token-file "$token"
