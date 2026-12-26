#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
name=analog-agent-harness-v1.0.0-linux-x86_64
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
out="$stage/$name"
mkdir -p dist "$out"/{bin,configs}
# The legacy opamp demo embeds its model path at compile time.
mkdir "$stage/source"
cp -R Cargo.toml Cargo.lock src configs skills "$stage/source/"
sed -i -E 's@("model_file_relative_to_library": ")[^"]+"@\1../models/spectre/ic-agent-model.scs"@' "$stage/source/src/opamp/design.json"
sed -i -E 's@^const PEX_RULES: .*@const PEX_RULES: \&str = "<PDK_ROOT>/rulefiles/TYPICAL";@' "$stage/source/src/eda_flow.rs"
export CARGO_TARGET_DIR="$PWD/target/package"
cargo build --locked --release --manifest-path "$stage/source/Cargo.toml"
binary="$CARGO_TARGET_DIR/release/ic-agent"
file "$binary" | grep -q 'ELF 64-bit.*x86-64'
install -m755 "$binary" "$out/bin/"
install -m755 scripts/release/{install,start}.sh "$out/"
install -m644 configs/pdk_template.json "$out/configs/"
install -m644 docs/README_USER.md "$out/"
for manifest in skills/*/manifest.json; do
  dir=$(dirname "$manifest")
  mkdir -p "$out/$dir"
  install -m644 "$manifest" "$dir/SKILL.md" "$out/$dir/"
done
for script in "$out"/*.sh; do bash -n "$script"; done
if LC_ALL=C grep -arPo '/home/project/|10\.161\.120\.118|/(?!cds\.lib\b)[^[:space:]"/]+\.(lib|lvs)\b|sk-[A-Za-z0-9_-]{20,}|-----BEGIN .*PRIVATE KEY-----|(password|api_key)=[A-Za-z0-9_-]{8,}' "$out" > "$stage/hits"; then
  echo 'Sensitive content detected' >&2
  exit 1
else
  status=$?
  [[ $status == 1 ]] || exit "$status"
fi
tar -C "$stage" -czf "$stage/$name.tar.gz" "$name"
mv "$stage/$name.tar.gz" dist/
ls -lh "dist/$name.tar.gz"
