#!/bin/sh
# Rust-only replay; native observations are explicitly reused from measured BEFORE.
set -eu
E=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
S="$E/../source"
test "$(git -C "$S" rev-parse HEAD)" = 5b726774bc759fba91deac1a90fc9d2b30dd6df0
cp "$E/client.rs" "$S/crates/modsec/examples/t2268_pair.rs"
(cd "$S" && cargo build --locked -p modsec --example t2268_pair) >"$E/after-corrected-build.log" 2>&1
python3 "$E/run-after-corrected.py"
python3 "$E/analyze.py" after-corrected
