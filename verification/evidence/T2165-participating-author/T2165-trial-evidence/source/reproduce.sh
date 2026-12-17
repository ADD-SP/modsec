#!/bin/bash
set -euo pipefail
# Extract this archive under /tmp; provide a source Git checkout with this commit.
repo=${1:-/workspace}
base=a4e9c7e5c65858a33ce0c11af6dc648c878ecadc
trial=/tmp/T2165-reproduce
root=/tmp/T2165-trial-evidence
pairs=/tmp/T2165-pairs
git -C "$repo" worktree add --detach "$trial" "$base"
test "$(git -C "$trial" rev-parse HEAD)" = "$base"
git -C "$trial" apply "$root/source/trial.patch"
export RUSTC_WRAPPER= RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/workspace/target
(cd "$trial"; cargo test --locked -p modsec --test replay_design_trial --test multi_match)
(cd "$trial"; cargo build --locked -p modsec)
(cd "$trial"; cargo +nightly fmt --all -- --check)
rustc --edition=2024 -D warnings "$pairs/source/client.rs" -L dependency="$CARGO_TARGET_DIR/debug/deps" --extern modsec="$CARGO_TARGET_DIR/debug/libmodsec.rlib" $(find "$CARGO_TARGET_DIR/debug/build" -type d -name out -printf '-L native=%p -L dependency=%p ') -o /tmp/T2165-reproduce-client
python3 "$pairs/source/run.py" /tmp/T2165-reproduce-client trial
python3 "$pairs/source/compare.py" before after trial
