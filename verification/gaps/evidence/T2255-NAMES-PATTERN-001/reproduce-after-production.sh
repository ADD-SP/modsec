#!/bin/sh
# Rust-only replay; native observations are explicitly reused from measured BEFORE.
set -eu
E=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
S="$E/../source"
test "$(git -C "$S" rev-parse HEAD)" = ca2aadfda950608f7220fee9dd4c6fdcb2311811
cp "$E/client.rs" "$S/crates/modsec/examples/t2268_pair.rs"
(cd "$S" && cargo build --locked -p modsec --example t2268_pair) >"$E/after-production-build.log" 2>&1
python3 "$E/run-after-production.py"
python3 "$E/analyze.py" after-production
