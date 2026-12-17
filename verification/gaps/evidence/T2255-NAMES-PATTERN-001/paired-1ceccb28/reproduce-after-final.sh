#!/bin/sh
# Rust-only replay; native observations are explicitly reused from measured BEFORE.
set -eu
E=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
S="$E/../source"
test "$(git -C "$S" rev-parse HEAD)" = 1ceccb28e0c262512c783621a3edf2a191a4add1
cp "$E/client.rs" "$S/crates/modsec/examples/t2268_pair.rs"
(cd "$S" && cargo build --locked -p modsec --example t2268_pair) >"$E/after-final-build.log" 2>&1
python3 "$E/run-after-final.py"
python3 "$E/analyze.py" after-final
