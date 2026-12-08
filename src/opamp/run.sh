set -euo pipefail

cd -- "$project" || { echo "Cannot enter project: $project" >&2; exit 1; }
project=$(pwd -P)
if [[ ! -r cds.lib ]]; then
    echo "Project has no readable cds.lib: $project" >&2
    exit 1
fi

# Follow literal INCLUDE/SOFTINCLUDE entries relative to each library table.
# Match only the PDK used by this design.
find_library() {
    local file=$1 depth=$2 keyword name path line
    local definition='^[[:space:]]*DEFINE[[:space:]]+([^[:space:]]+)[[:space:]]+("[^"]+"|[^[:space:]]+)'
    local include='^[[:space:]]*(INCLUDE|SOFTINCLUDE)[[:space:]]+("[^"]+"|[^[:space:]]+)'
    [[ $depth -le 16 && -r $file ]] || return 0
    while IFS= read -r line || [[ -n $line ]]; do
        if [[ $line =~ $definition ]]; then
            name=${BASH_REMATCH[1]}
            [[ $name == "$pdk" ]] || continue
            path=${BASH_REMATCH[2]}
            keyword=DEFINE
        elif [[ $line =~ $include ]]; then
            keyword=${BASH_REMATCH[1]}
            path=${BASH_REMATCH[2]}
        else
            continue
        fi
        path=${path#\"}
        path=${path%\"}
        [[ $path = /* ]] || path="${file%/*}/$path"
        if [[ $keyword == DEFINE ]]; then
            library=$path
        else
            find_library "$path" "$((depth + 1))"
        fi
    done < "$file"
}

library=
find_library "$project/cds.lib" 0
if [[ -z $library || ! -r "$library/$model_relative" ]]; then
    echo "Cannot locate $pdk TT Spectre model through $project/cds.lib" >&2
    exit 1
fi
model=$(realpath -- "$library/$model_relative")
case "$model" in
    *\"*|*\\*|*$'\n'*|*$'\r'*) echo 'Unsupported character in Spectre model path' >&2; exit 1 ;;
esac

spectre=$(command -v spectre || true)
if [[ -z $spectre && -x /opt/cadence/SPECTRE231/bin/spectre ]]; then
    spectre=/opt/cadence/SPECTRE231/bin/spectre
fi
if [[ -z $spectre ]]; then
    echo 'Cannot locate Spectre on the execution host' >&2
    exit 1
fi
# Cadence launchers can be symlinks to a dispatcher that relies on argv[0].
spectre=$(realpath -s -- "$spectre")
run=$(mktemp -d "$project/basic-opamp.XXXXXXXX")
printf 'ic-agent-opamp-run-dir %s\n' "$run" >&2
cd -- "$run"
# Include the run path in any failure after creation so the original logs are discoverable.
trap 'rc=$?; echo "Spectre run failed (status $rc): $run" >&2' ERR
printf '%s' "$design" > design.json
printf 'simulator lang=spectre\ninclude "%s" section=%s\n%s\n' "$model" "$corner" "$netlist" > input.scs
if "$spectre" input.scs -format psfascii -raw psf +log spectre.log > console.log 2>&1; then
    grep -Fq 'spectre completes with 0 errors' spectre.log
else
    result=$?
    tail -n 12 spectre.log console.log >&2 || true
    echo "Spectre run failed (status $result): $run" >&2
    exit "$result"
fi
test -s psf/bias.dc
test -s psf/openloop.ac

# Transport the saved numeric values and leave the full PSF on the execution host.
printf '\nic-agent-opamp-v1\n%s\n%s\n%s\n%s\n' "$(hostname -s)" "$run" "$spectre" "$model"
awk '
    FNR == 1 { values = 0 }
    /^"version" / && FILENAME == ARGV[1] { print "version", $2 }
    /^VALUE$/ { values = 1; next }
    /^END$/ { values = 0; next }
    !values { next }
    FILENAME == ARGV[1] && /^"(VDD:p|vinp|vinn|ibias|vout|tail|mirror|vdd)" / {
        print "dc", $1, $3
    }
    FILENAME == ARGV[2] && /^"(freq|vinp|vinn|vout)" / {
        gsub(/[()"]/, "")
        print "ac", $0
    }
' psf/bias.dc psf/openloop.ac

if [[ $native_oa == yes ]]; then
    printf '\nic-agent-opamp-oa-sources\n'
    # Rust checks both saved files before opening any writable OA view.
    cat -- design.json
    printf '\nic-agent-opamp-input.scs\n'
    cat -- input.scs
fi
