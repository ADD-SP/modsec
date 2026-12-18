#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
r=verification/count-multimatch-rounds
w=${WORK:-/tmp/t2863-probe}; out=${OUT:-$r/after}
mkdir -p "$w/src" "$out"
cp "$r/client.rs" "$w/src/main.rs"; cp "$r/client.Cargo.lock" "$w/Cargo.lock"
printf '[package]\nname="combined-probe"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/crates/modsec"}\n' "${SOURCE_ROOT:-$PWD}" > "$w/Cargo.toml"
cargo build --manifest-path "$w/Cargo.toml" --offline --locked --message-format=json > "$w/build.json"
bin=$(python3 - "$w/build.json" <<'PY'
import json,sys
for line in open(sys.argv[1]):
 d=json.loads(line)
 if d.get('reason')=='compiler-artifact' and d.get('executable') and d['target']['name']=='combined-probe': print(d['executable'])
PY
)
test -x "$bin"
g++ "$r/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$w/native"
for f in "$r"/inputs/*.conf; do
 n=$(basename "$f" .conf)
 uris=('/basket?mango=a&mango=b' '/basket')
 if [[ $n == original ]]; then uris=('/?mango=a' '/?mango=a&mango=b'); fi
 if [[ $n == post ]]; then export FORM=1; else unset FORM; fi
 "$w/native" "$f" "${uris[@]}" > "$out/$n.native.out" 2> "$out/$n.native.err"
 "$bin" "$f" "${uris[@]}" > "$out/$n.rust.out"
done
