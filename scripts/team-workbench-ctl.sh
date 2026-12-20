#!/usr/bin/env bash
set -euo pipefail
usage() { echo "Usage: $0 {start|stop|restart|status} [zyn|yl|fjx|wjs|zxy]" >&2; exit 2; }
(( $# >= 1 && $# <= 2 )) || usage
action=$1
case $action in start|stop|restart|status) ;; *) usage ;; esac
members=(zyn yl fjx wjs zxy)
found=false
for i in "${!members[@]}"; do
    user=${members[i]}
    [[ $# == 1 || $2 == "$user" ]] || continue
    found=true
    port=$((8780+i))
    unit=ic-agent-v3-web-$user.service
    if [[ $action == status ]]; then
        printf '%s :%s ' "$user" "$port"
        systemctl is-active "$unit" || true
        continue
    fi
    (( EUID == 0 )) || { echo "Run as root" >&2; exit 1; }
    if [[ $action == stop ]]; then
        if systemctl is-active --quiet "$unit"; then systemctl stop "$unit"; fi
        continue
    fi
    home=$(getent passwd "$user" | cut -d: -f6)
    token=$home/.config/ic-agent-web.token
    [[ -f $token && ! -L $token && -s $token && $(stat -c '%U:%a' "$token") == "$user:600" ]] ||
        { echo "Expected $user-owned mode 0600 token at $token" >&2; exit 1; }
    if systemctl is-active --quiet "$unit"; then
        if [[ $action == restart ]]; then systemctl restart "$unit"; fi
        continue
    fi
    systemd-run --unit="$unit" --uid="$user" --property=WorkingDirectory=/opt/ic-agent-v3 \
        --property=UMask=0077 --setenv="HOME=$home" --setenv="IC_AGENT_STATE_DIR=$home/.ic-agent-v3/state" \
        /usr/local/bin/ic-agent-v3 web --bind "0.0.0.0:$port" --auth-token-file "$token"
done
$found || usage
