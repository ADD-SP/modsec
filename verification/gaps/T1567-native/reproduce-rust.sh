#!/bin/sh
set -eu
cd "$(dirname "$0")"
repo=$(CDPATH= cd -- ../../.. && pwd)
scratch=$(mktemp -d /tmp/t1567-baseline.XXXXXX)
trap 'rm -rf "$scratch"' EXIT HUP INT TERM
# Exact T-1567 base commit, not moving main or PR metadata.
git -C "$repo" archive 5500bfd96500299f674d00ca514cbc9d8c4005fe | tar -x -C "$scratch"
mkdir -p "$scratch/crates/modsec/examples"
cp probe.rs "$scratch/crates/modsec/examples/t1567_probe.rs"
(cd "$scratch" && RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t1567-rust-target cargo build --offline --locked -p modsec --example t1567_probe) >build.stdout 2>build.stderr
sh run-rust.sh >run-rust.stdout 2>run-rust.stderr
python3 compare.py >compare.stdout
python3 check_observations.py >check-observations.stdout
# No native execution. Original native commands retained separately in reproduce.sh.
