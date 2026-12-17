#!/bin/sh
# Rust-only replay; native observations are explicitly reused from measured BEFORE.
set -eu
E=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
S="$E/../source"
test "$(git -C "$S" rev-parse HEAD)" = 35b17d72ff6d8691268087d5fd6c6aef558447d7
cp "$E/client.rs" "$S/crates/modsec/examples/t2268_pair.rs"
(cd "$S" && cargo build --locked -p modsec --example t2268_pair) >"$E/after-build.log" 2>&1
python3 "$E/run-after.py"
python3 "$E/analyze.py" after
