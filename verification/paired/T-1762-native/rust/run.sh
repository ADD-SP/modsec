#!/usr/bin/env bash
set -eu
bundle=$(cd -- "$(dirname -- "$0")" && pwd)
repo=${1:?usage: bash run.sh REPOSITORY [REVISION] [OUTPUT_DIRECTORY]}
revision=${2:-53088c7faff9749512073a43ca8397886f7c226e}
out=${3:-$(mktemp -d /tmp/t1762-public-replay.XXXXXX)}
mkdir -p "$out/checkout" "$out/evidence"
out=$(cd "$out" && pwd)
git -C "$repo" archive "$revision" | tar -x -C "$out/checkout"
mkdir -p "$out/checkout/crates/modsec/examples"
cp "$bundle/source/t1762_observe.rs" "$out/checkout/crates/modsec/examples/"
cd "$out/checkout"
printf '%s\n' "$revision" > "$out/evidence/revision.txt"
# Separate commands/logs; a failed later step never negates successful earlier steps.
RUSTFLAGS='-D warnings' cargo build -p modsec --example t1762_observe --locked > "$out/evidence/build.txt" 2>&1
RUSTFLAGS='-D warnings' cargo test -p modsec --example t1762_observe --locked > "$out/evidence/test.txt" 2>&1
cargo +nightly fmt --all -- --check > "$out/evidence/fmt-check.txt" 2>&1
RUSTFLAGS='-D warnings' cargo clippy -p modsec --example t1762_observe --locked -- -D warnings > "$out/evidence/clippy.txt" 2>&1
# This root's identical physical rules and inputs are also bound to saved native records.
./target/debug/examples/t1762_observe "$bundle/.." > "$out/evidence/rust-raw.tsv" 2> "$out/evidence/run-stderr.txt"
python3 "$bundle/source/compare.py" "$bundle/.." "$out/evidence/rust-raw.tsv" "$out/evidence" > "$out/evidence/comparison-output.txt" 2>&1
cat "$out/evidence/comparison-output.txt"
