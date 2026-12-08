set -eu
run=$1
cell=$2
ciw=$3
work=$run/native-oa
umask 077
mkdir -- "$work"
cd -- "$work"
printf 'INCLUDE "%s"\n' "$4" > cds.lib
printf 'asimenv.startup projectDir string "%s/cadence"\n' "$work" > .cdsenv
cat > create.ocn
# Locate OCEAN in the installation of the authenticated project CIW.
ciw_binary=$(readlink -e "/proc/$ciw/exe")
ocean="${ciw_binary%/64bit/virtuoso}/ocean"
test -x "$ocean"
export CDS_Netlisting_Mode=Analog CDS_LOAD_ENV=CWD
timeout -k 2s 90s "$ocean" -nograph < create.ocn > ocean.log 2>&1
native="cadence/$cell/spectre/schematic/netlist"
test -s "$native/input.scs"
grep -Eq 'Errors: 0[[:space:]]+Warnings: 0' ocean.log
test -s "$native/netlist"
cat -- "$native/netlist"
