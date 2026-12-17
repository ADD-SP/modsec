#!/bin/sh
# Rust-only replay; native observations are explicitly reused from measured BEFORE.
set -eu
E=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
S="$E/../source"
test "$(git -C "$S" rev-parse HEAD)" = e5c4659f71a4770fdb77e3f8e7f16f1484a5d70d
cp "$E/client.rs" "$S/crates/modsec/examples/t2268_pair.rs"
(cd "$S" && cargo build --locked -p modsec --example t2268_pair) >"$E/after-replay-build.log" 2>&1
python3 "$E/run-after-replay.py"
python3 "$E/analyze.py" after-replay
