#!/usr/bin/env bash
# Reproduce in a clean source checkout; creates detached Rust checkout and targets under temporary root.
set -euo pipefail
BUNDLE=$(cd "$(dirname "$0")" && pwd)
POST=${POST:-/workspace}
ROOT=${ROOT:-$(mktemp -d /tmp/t1685.XXXXXX)}
PRE=$ROOT/pre
BEFORE=8542d81c6971b4cd43e867de4ac31a9d497157fb
AFTER=be7ed70c73605805d6d86be58c5ce584b653830b
exec > >(tee "$BUNDLE/reproduce.stdout") 2> >(tee "$BUNDLE/reproduce.stderr" >&2)
set -x
[ "$(git -C "$POST" rev-parse HEAD)" = "$AFTER" ]
git -C "$POST" merge-base --is-ancestor "$BEFORE" "$AFTER"
git -C "$POST" worktree add --detach "$PRE" "$BEFORE"
git -C "$PRE" rev-parse HEAD
git -C "$POST" rev-parse HEAD
python3 "$BUNDLE/prepare.py"
cp "$BUNDLE/rust-after.rs" "$POST/crates/modsec/examples/t1685_paired.rs"
cp "$BUNDLE/rust-before.rs" "$PRE/crates/modsec/examples/t1685_paired.rs"
g++ -std=c++17 "$BUNDLE/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$ROOT/native" >"$BUNDLE/native-build.stdout" 2>"$BUNDLE/native-build.stderr"
for c in original progress state body; do
 "$ROOT/native" "$BUNDLE/$c.conf" "$BUNDLE/inputs.tsv" >"$BUNDLE/native-$c.stdout" 2>"$BUNDLE/native-$c.stderr"
 (cd "$PRE"; CARGO_TARGET_DIR="$ROOT/target-before" cargo run --locked -p modsec --example t1685_paired -- "$BUNDLE/$c.conf" "$BUNDLE/inputs.tsv" default) >"$BUNDLE/before-$c-default.stdout" 2>"$BUNDLE/before-$c-default.stderr"
 for mode in default opt; do
 (cd "$POST"; CARGO_TARGET_DIR="$ROOT/target-after" cargo run --locked -p modsec --example t1685_paired -- "$BUNDLE/$c.conf" "$BUNDLE/inputs.tsv" "$mode") >"$BUNDLE/after-$c-$mode.stdout" 2>"$BUNDLE/after-$c-$mode.stderr"
 done
done
python3 "$BUNDLE/compare.py"
