#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
r=$PWD/verification/request-count-capture
w=${WORK:-/tmp/t2857-probe}; out=${OUT:-$r/after}
mkdir -p "$w/src" "$out"
cp "$r/client.rs" "$w/src/main.rs"
cp verification/regex-count-admission/client.Cargo.lock "$w/Cargo.lock"
printf '[package]\nname="combined-probe"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/crates/modsec"}\n' "$PWD" > "$w/Cargo.toml"
git rev-parse HEAD > "$out/revision.txt"
git diff --exit-code HEAD -- crates/modsec/src crates/modsec/Cargo.toml Cargo.toml Cargo.lock > "$out/engine-source.diff"
cargo metadata --manifest-path "$w/Cargo.toml" --locked --offline --format-version=1 > "$out/metadata.json"
python3 - "$out/metadata.json" "$PWD/crates/modsec/Cargo.toml" <<'PYMETA'
import json, pathlib, sys
packages = json.load(open(sys.argv[1]))['packages']
paths = [pathlib.Path(p['manifest_path']).resolve() for p in packages if p['name'] == 'modsec']
assert paths == [pathlib.Path(sys.argv[2]).resolve()], paths
PYMETA
# Cargo owns the executable location (including inherited CARGO_TARGET_DIR).
# Never execute an assumed target/debug path that could contain a stale build.
cargo build --manifest-path "$w/Cargo.toml" --offline --locked --message-format=json > "$out/build.jsonl"
client=$(python3 - "$out/build.jsonl" <<'PY'
import json, sys
rows = [json.loads(line) for line in open(sys.argv[1])]
bins = [row['executable'] for row in rows
        if row.get('reason') == 'compiler-artifact'
        and row.get('target', {}).get('name') == 'combined-probe'
        and row.get('executable')]
assert len(bins) == 1, bins
print(bins[0])
PY
)
printf '%s\n' "$client" > "$out/client-path.txt"
sha256sum "$client" > "$out/client-sha256.txt"
g++ "$r/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$w/native"
mapfile -t uris < "$r/inputs/uris.txt"
for f in "$r"/inputs/*.conf; do
 n=$(basename "$f" .conf)
 for mode in query form; do
  if [[ $mode == form ]]; then export FORM=1; else unset FORM; fi
  "$w/native" "$f" "${uris[@]}" > "$out/$n.$mode.native.out" 2> "$out/$n.$mode.native.err"
  "$client" "$f" "${uris[@]}" > "$out/$n.$mode.rust.out"
 done
done
