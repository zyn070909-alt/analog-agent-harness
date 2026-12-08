set -eu
work=$1
cd -- "$work"
cat > input.scs
spectre=$(command -v spectre || true)
if [ -z "$spectre" ]; then
    spectre=/opt/cadence/SPECTRE231/bin/spectre
fi
test -x "$spectre"
timeout -k 2s 90s "$spectre" input.scs -format psfascii -raw psf +log spectre.log > console.log 2>&1
grep -Fq 'spectre completes with 0 errors' spectre.log
test -s psf/bias.dc
test -s psf/openloop.ac

printf '\nic-agent-opamp-v1\n%s\n%s\n%s\n%s\n' "$(hostname -s)" "$work" "$spectre" "$2"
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
