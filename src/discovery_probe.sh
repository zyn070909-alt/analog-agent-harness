# Arguments are set by the Rust caller in the stdin script.
# Send NUL-delimited records so paths and tool output can contain newlines.
set -o pipefail
export LC_ALL=C
unset CDPATH BASH_ENV ENV

project_given=$1
project=$2
shift 2
IFS= read -r -d '' initial_cwd < <(cd -P . && printf '%s\0' "$PWD") || exit 70
host=$(command -p hostname) || exit 70
user=$(command -p id -un) || exit 70

record() {
    printf '%s\0' "$@"
}

absolute_path() {
    case $1 in
        '~') absolute=$HOME ;;
        '~/'*) absolute="$HOME/${1:2}" ;;
        /*) absolute=$1 ;;
        *) absolute="${initial_cwd%/}/$1" ;;
    esac
}

printf '\nanalog-harness-discovery-v1\0'
record identity "$host" "$user" "$initial_cwd"
if [[ $project_given = 1 ]]; then
    absolute_path "$project"
    project=$absolute
    cds_lib="${project%/}/cds.lib"
    if IFS= read -r -d '' canonical_dir < <(cd -P -- "$project" 2>/dev/null && printf '%s\0' "$PWD"); then
        project=$canonical_dir
        cds_lib="${project%/}/cds.lib"
        if [[ -f $cds_lib ]] &&
            size=$(command -p cat -- "$cds_lib" 2>/dev/null | command -p wc -c); then
            record project "$project" "$cds_lib" "$size" ''
        else
            record project "$project" "$cds_lib" '' 'cds.lib is missing, unreadable, or not a regular file'
        fi
    else
        record project "$project" "$cds_lib" '' 'cannot enter project directory'
    fi
fi

installations=()
shopt -s nullglob dotglob
add_root() {
    local root child
    absolute_path "$1"
    root=$absolute
    if [[ -d $root && -r $root && -x $root ]]; then
        installations+=("$root")
        for child in "${root%/}"/*; do
            [[ -d $child ]] && installations+=("$child")
        done
    elif [[ $2 = explicit || -e $root ]]; then
        record root "$root" 'installation root is missing, unreadable, or not a directory'
    fi
}
add_root /opt/cadence default
for root in "$@"; do
    add_root "$root" explicit
done

probe_entry() {
    local entry=$1 source=$2 directory parent resolved selected=0 output status
    [[ -f $entry && -x $entry ]] || return 0
    directory=${entry%/*}
    IFS= read -r -d '' parent < <(command -p realpath -z -- "${directory:-/}" 2>/dev/null) || return 0
    [[ ! ${seen[$parent]+present} ]] || return 0
    seen[$parent]=1
    IFS= read -r -d '' resolved < <(command -p realpath -z -- "$entry" 2>/dev/null) || resolved=''
    if [[ $source = PATH && $path_selected = 0 ]]; then
        selected=1
        path_selected=1
    fi
    output=$(
        cd / || exit 70
        unset DISPLAY WAYLAND_DISPLAY
        command -p timeout -k 1s 8s "$entry" "$argument" </dev/null 2>&1
    )
    status=$?
    record candidate "$tool" "$entry" "$resolved" "$source" "$selected" "$status" "${output:0:4000}"
}

probe_tool() {
    local tool=$1 argument=$2 path_selected=0
    shift 2
    local -A seen=()
    local remaining=${PATH-} directory installation layout
    while :; do
        directory=${remaining%%:*}
        # Keep empty components, which refer to the initial working directory.
        absolute_path "${directory:-.}"
        probe_entry "${absolute%/}/$tool" PATH
        [[ $remaining = *:* ]] || break
        remaining=${remaining#*:}
    done
    for installation in "${installations[@]}"; do
        for layout in '' "$@"; do
            probe_entry "${installation%/}${layout:+/$layout}/$tool" installation
        done
    done
}

probe_tool virtuoso -W tools/dfII/bin tools/bin bin
probe_tool spectre -W bin tools/bin tools/spectre/bin
probe_tool xrun -version tools/bin bin
record end
