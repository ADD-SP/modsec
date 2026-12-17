#!/bin/bash
set -eu
# Args: exact before checkout, exact after checkout; no project edits outside disposable clones.
ROOT=$(cd "$(dirname "$0")" && pwd)
BEFORE=$(realpath "$1"); AFTER=$(realpath "$2")
test "$(git -C "$BEFORE" rev-parse HEAD)" = 918088f8155815271e8245f2bfa8baea46caadc1
test "$(git -C "$AFTER" rev-parse HEAD)" = 6880ef2887ac63dacc1d51591a9f59a5f4da00fe
OUT=${OUT:-$(mktemp -d /tmp/protocol-out.XXXXXX)}; mkdir -p "$OUT"
{ git -C "$BEFORE" rev-parse HEAD; git -C "$AFTER" rev-parse HEAD; rustc --version; cargo --version; c++ --version | head -1; pkg-config --modversion modsecurity; pkg-config --cflags --libs modsecurity; sha256sum /opt/modsecurity-v3.0.17.tar.gz; } > "$OUT/versions.txt"
c++ -std=c++17 "$ROOT/client.cpp" $(pkg-config --cflags --libs modsecurity) -o "$OUT/native" >"$OUT/native-build.stdout" 2>"$OUT/native-build.stderr"
for side in before after; do
 if [ "$side" = before ]; then TREE=$BEFORE; else TREE=$AFTER; fi
 cp "$ROOT/client.rs" "$TREE/crates/modsec/examples/protocol_pair.rs"
 (cd "$TREE"; cargo build --locked -p modsec --example protocol_pair) >"$OUT/$side-build.stdout" 2>"$OUT/$side-build.stderr"
 # cargo run locates the actual target without inspecting private build configuration.
 (cd "$TREE"; cargo run --locked -p modsec --example protocol_pair -- "$ROOT") >"$OUT/$side-rust.raw" 2>"$OUT/$side-rust.stderr"
 "$OUT/native" "$ROOT" >"$OUT/$side-native.raw" 2>"$OUT/$side-native.stderr"
done
printf '%s\n' "$OUT"
python3 "$ROOT/compare.py" "$OUT" > "$OUT/comparator.stdout" 2> "$OUT/comparator.stderr"
# OUT/native is temporary output, never include it when archiving evidence.
