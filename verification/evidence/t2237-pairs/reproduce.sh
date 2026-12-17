#!/usr/bin/env bash
set -euo pipefail
# Reuse the physical fixtures: this script neither generates nor replaces them.
# args: accessible local product repository, exact revision, result label (before/after)
root=$(cd "$(dirname "$0")" && pwd)
repo=$1; revision=$2; label=$3
work=$(mktemp -d /tmp/t2237-source-XXXXXX)
git clone --quiet --shared --no-checkout "$repo" "$work"
git -C "$work" checkout --quiet --detach "$revision"
test "$(git -C "$work" rev-parse HEAD)" = "$revision"
test -z "$(git -C "$work" status --porcelain)"
printf '%s\n' "$revision" > "$root/raw/source-$label.txt"
cp "$root/client.rs" "$work/crates/modsec/examples/t2237_pair.rs"
(cd "$work"; RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t2237-target cargo build --locked -p modsec --example t2237_pair) > "$root/raw/build-$label.log" 2>&1
# Build native from source. To preserve historical native records when repeating
# AFTER, set ONLY_RUST=1; unchanged original native measurements are reused.
if [[ ${ONLY_RUST:-0} != 1 ]]; then
 g++ -std=c++17 "$root/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2237-native > "$root/raw/build-native.log" 2>&1
fi
for f in "$root"/fixtures/*.conf; do
 n=$(basename "$f" .conf)
 /tmp/t2237-target/debug/examples/t2237_pair "$f" "$root/inputs.tsv" > "$root/raw/$label-$n.tsv"
 if [[ ${ONLY_RUST:-0} != 1 ]]; then /tmp/t2237-native "$f" "$root/inputs.tsv" > "$root/raw/native-$n.tsv" 2> "$root/raw/native-$n.stderr"; fi
done
python3 "$root/compare.py" "$label" > "$root/summary-$label.txt"
