#!/bin/bash
set -eu
# Extract source-only evidence first. Run from any checkout containing pinned BASE.
E="$(cd "$(dirname "$0")"; pwd)"
BASE=c3336fa2e36150d87d6160799399df3223d36ec8
REV="${1:-$BASE}"
DEST="${2:-/tmp/repro-t2378}"
git worktree add --detach "$DEST" "$REV"
test "$(git -C "$DEST" rev-parse HEAD)" = "$REV"
cp "$E/rust.rs" "$DEST/crates/modsec/examples/count_pairs2378.rs"
g++ -std=c++17 "$E/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/native-t2378
for c in public altered; do
 (cd "$DEST"; cargo run --locked -p modsec --example count_pairs2378 -- "$E/$c") >"/tmp/$c.rust.raw"
 /tmp/native-t2378 "$E/$c" >"/tmp/$c.native.raw" 2>"/tmp/$c.native.stderr"
done
