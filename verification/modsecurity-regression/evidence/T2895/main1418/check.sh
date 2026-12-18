#!/bin/bash
set -u
export CARGO_NET_OFFLINE=true
out=/tmp/t2895-main1418
mkdir -p "$out"
git rev-parse HEAD > "$out/revision.txt"
{ rustc -Vv; cargo -V; cargo +nightly fmt --version; pkg-config --modversion modsecurity; sha256sum Cargo.lock; } > "$out/versions.txt" 2>&1
check() { name=$1; shift; printf '%q ' "$@" > "$out/$name.command"; echo >> "$out/$name.command"; "$@" > "$out/$name.log" 2>&1; echo "$name $?" | tee -a "$out/status.txt"; }
check message_logging cargo test -p modsec --test message_logging --locked
check default-action cargo test -p modsec --test default_action_groups --locked
check replay cargo test -p modsec-reference-regression-replay --locked
check replay-build cargo build -p modsec-reference-regression-replay --locked
check python python3 -m unittest discover -s verification/modsecurity-regression
check workspace cargo test --workspace --locked
check clippy cargo clippy --workspace --all-targets --locked -- -D warnings
check fmt cargo +nightly fmt --all -- --check
check ordinary-server python3 verification/modsecurity-regression/paired.py /opt/modsecurity-3.0.17/test/test-cases/regression --ordinary-server-logs --rust target/debug/modsec-reference-regression-replay --output "$out/ordinary-server"
check ordinary-audit python3 verification/modsecurity-regression/paired.py /opt/modsecurity-3.0.17/test/test-cases/regression --ordinary-audit --rust target/debug/modsec-reference-regression-replay --output "$out/ordinary-audit"
tar --exclude='*/bin' -czf /tmp/t2895-main1418-checks.tar.gz -C /tmp t2895-main1418
cat "$out/status.txt"
