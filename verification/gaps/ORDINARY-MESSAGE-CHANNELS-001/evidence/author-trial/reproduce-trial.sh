#!/bin/bash
# Run from a clean disposable git checkout of exact d661a5a0; no native rerun.
set -eu
B=$(cd "$(dirname "$0")" && pwd)
D="$B/paired2171"
test "$(git rev-parse HEAD)" = d661a5a00d01600e3fe8cab843ebaa1071098ece
test -z "$(git status --porcelain)"
git apply --check "$B/ordered-channel-trial.patch"
git apply "$B/ordered-channel-trial.patch"
sha256sum -c "$B/source-manifest.sha256" > "$B/checks/source-manifest-reproduced.log"
cp "$B/sources/probe2171.rs" crates/modsec/examples/probe2171.rs
mkdir -p "$B/checks"
RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example probe2171 > "$B/checks/reproduced-build.log" 2>&1
RUSTFLAGS='-D warnings' cargo test --locked -p modsec --test repeated_logging > "$B/checks/reproduced-tests.log" 2>&1
RUSTFLAGS='-D warnings' cargo clippy --locked -p modsec --lib -- -D warnings > "$B/checks/reproduced-clippy.log" 2>&1
cargo +nightly fmt --all -- --check > "$B/checks/reproduced-fmt.log" 2>&1
for mode in RelevantOnly On Off original-pear Matrix-RelevantOnly Matrix-On Matrix-Off; do
 input=inputs.tsv; case "$mode" in original-pear) input=pear-inputs.tsv;; Matrix-*) input=matrix.tsv;; esac
 RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example probe2171 -- "$D" "$mode" "$input" > "$B/trial-$mode.out" 2> "$B/checks/reproduced-$mode.log"
done
python3 "$B/compare-trial.py"
