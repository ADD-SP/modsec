#!/bin/bash
set -eu
: "${PRODUCT:?exact disposable product checkout required}"
: "${LABEL:?before or after label required}"
E=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$E/$LABEL"
git -C "$PRODUCT" rev-parse HEAD > "$E/$LABEL/endpoint.txt"
mkdir -p "$PRODUCT/crates/modsec/examples"
cp "$E/client.rs" "$PRODUCT/crates/modsec/examples/t2393_pair.rs"
(cd "$PRODUCT" && cargo build --locked -p modsec --example t2393_pair --message-format=json > "$E/$LABEL/rust-build.jsonl" 2> "$E/$LABEL/rust-build.stderr")
RUST=$(python3 - "$E/$LABEL/rust-build.jsonl" <<'PY'
import json,sys
for l in open(sys.argv[1]):
 r=json.loads(l)
 if r.get('target',{}).get('name')=='t2393_pair' and r.get('executable'): print(r['executable'])
PY
)
c++ -std=c++17 -Wall -Wextra -Werror "$E/client.cpp" $(pkg-config --cflags --libs modsecurity) -o "$E/native-client" > "$E/$LABEL/native-build.stdout" 2> "$E/$LABEL/native-build.stderr"
python3 "$E/run.py" "$LABEL" "$RUST" "$E/native-client"
