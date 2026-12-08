set -eu

private_directory() {
    [ -d "$1" ] && [ ! -L "$1" ] &&
        [ "$(stat -c '%u:%a' -- "$1")" = "$uid:700" ]
}

process_flag() {
    tr '\000' '\n' < "$1/cmdline" | awk -v key="$2" 'take {print; exit} $0 == key {take=1}'
}

uid=$(id -u)
host=$(hostname)
project=$1
case "$project" in
    '~/'*) project=$HOME/${project#\~/} ;;
esac
[ "${project##*/}" = cds.lib ] || project=$project/cds.lib
cdslib=$(realpath -e -- "$project") || exit 66
[ -f "$cdslib" ] && [ -r "$cdslib" ] || exit 66
root=$HOME/.virtuoso-bridge/analog-harness

printf '%s\0' "$host" "$(id -un)" "$cdslib"
for proc in /proc/[0-9]*; do
    { IFS= read -r name < "$proc/comm"; } 2>/dev/null || continue
    [ "$name" = virtuoso ] || continue
    [ "$(stat -c %u -- "$proc" 2>/dev/null)" = "$uid" ] || continue
    library=$(process_flag "$proc" -cdslib) || continue
    [ -n "$library" ] || continue
    workdir=$(readlink -- "$proc/cwd") || continue
    case "$library" in /*) ;; *) library=$workdir/$library ;; esac
    [ "$(realpath -e -- "$library" 2>/dev/null)" = "$cdslib" ] || continue
    setup=$(process_flag "$proc" -restore) || continue
    [ "${setup##*/}" = virtuoso_setup.il ] || continue
    directory=${setup%/*}
    private_directory "$directory" || continue
    if [ "${directory%/*}" = "$root" ] && private_directory "$root"; then
        own=1
        profile=$(cat -- "$directory/profile") || continue
    else
        own=0
        leaf=${directory##*/}
        case "$leaf" in
            virtuoso_bridge_*) profile=${leaf#virtuoso_bridge_} ;;
            *) continue ;;
        esac
    fi
    ciw=${proc##*/}
    daemon=
    port=
    if [ -f "$directory/daemon_identity.txt" ]; then
        identity=$directory/daemon_identity.txt
        identity_host=$(sed -n 's/^host=//p' "$identity")
        daemon=$(sed -n 's/^pid=//p' "$identity")
        port=$(sed -n 's/^bind=127\.0\.0\.1://p' "$identity")
        case "$daemon:$port" in *[!0-9:]*|:*|*:) daemon= ;; esac
        if [ -n "$daemon" ] && [ "$identity_host" = "$host" ] &&
            [ "$(stat -c %u -- "/proc/$daemon" 2>/dev/null)" = "$uid" ] &&
            tr '\000' '\n' < "/proc/$daemon/cmdline" | grep -Fxq -- "$directory/ramic_bridge_daemon_3.py"; then
            ancestor=$daemon
            while [ "$ancestor" != "$ciw" ] && [ "$ancestor" -gt 1 ]; do
                ancestor=$(awk '/^PPid:/ { print $2 }' "/proc/$ancestor/status") || break
                [ -n "$ancestor" ] || break
            done
            [ "$ancestor" = "$ciw" ] || daemon=
        else
            daemon=
        fi
    fi
    printf '%s\0' "$own" "$profile" "$ciw" "$workdir" "$setup" "$daemon" "$port"
done
