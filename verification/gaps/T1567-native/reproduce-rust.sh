#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p source
# Exact T1567 workspace.base, not moving main or a PR metadata base.
tar -xzf baseline-source.tar.gz -C source
mkdir -p source/crates/modsec/examples
cp probe.rs source/crates/modsec/examples/t1567_probe.rs
(cd source && RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t1567-rust-target cargo build --offline --locked -p modsec --example t1567_probe) >build.stdout 2>build.stderr
sh run-rust.sh >run-rust.stdout 2>run-rust.stderr
python3 compare.py >compare.stdout
python3 check_observations.py >check-observations.stdout
# No native execution. Original native commands retained separately in reproduce.sh.
