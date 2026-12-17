#!/usr/bin/env bash
set -euo pipefail
# SOURCE must name a clean disposable source checkout of the recorded endpoint.
# Commands use inherited Cargo settings; target/ is never deleted or relocated.
: "${SOURCE:?disposable source checkout required}"
ROOT="$(cd "$(dirname "$0")" && pwd)"
LABEL="${LABEL:-before}"
cp "$ROOT/client.rs" "$SOURCE/crates/modsec/examples/t2392_pair.rs"
c++ -std=c++17 "$ROOT/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2392-native
cp "$ROOT/standard-cases.txt" "$ROOT/cases.txt"
/tmp/t2392-native "$ROOT" > "$ROOT/native.raw" 2>"$ROOT/native-version.txt"
(cd "$SOURCE" && cargo run --locked -p modsec --example t2392_pair -- "$ROOT") > "$ROOT/$LABEL.raw" 2>"$ROOT/$LABEL-build.log"
cp "$ROOT/original-cases.txt" "$ROOT/cases.txt"
/tmp/t2392-native "$ROOT" > "$ROOT/original-native.raw" 2>"$ROOT/native-version.txt"
(cd "$SOURCE" && cargo run --locked -p modsec --example t2392_pair -- "$ROOT") > "$ROOT/original-$LABEL.raw" 2>"$ROOT/original-$LABEL-build.log"
cp "$ROOT/standard-cases.txt" "$ROOT/cases.txt"
python3 "$ROOT/compare.py"
