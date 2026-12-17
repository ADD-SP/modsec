#!/usr/bin/env bash
set -euo pipefail
: "${SOURCE:?clean disposable checkout of b28c4b48d7a7fe96c8a82740b2fb8a00e36da01d}"
ROOT="$(cd "$(dirname "$0")" && pwd)"
test "$(git -C "$SOURCE" rev-parse HEAD)" = b28c4b48d7a7fe96c8a82740b2fb8a00e36da01d
cp "$ROOT/client.rs" "$SOURCE/crates/modsec/examples/t2392_pair.rs"
cp "$ROOT/standard-cases.txt" "$ROOT/cases.txt"
(cd "$SOURCE" && cargo run --locked -p modsec --example t2392_pair -- "$ROOT") >"$ROOT/after.raw" 2>"$ROOT/after-build.log"
cp "$ROOT/original-cases.txt" "$ROOT/cases.txt"
(cd "$SOURCE" && cargo run --locked -p modsec --example t2392_pair -- "$ROOT") >"$ROOT/original-after.raw" 2>"$ROOT/original-after-build.log"
cp "$ROOT/standard-cases.txt" "$ROOT/cases.txt"
python3 "$ROOT/validate-after.py" >"$ROOT/after-validation.txt"
