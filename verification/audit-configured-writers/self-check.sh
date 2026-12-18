#!/bin/bash
# Offline finite functional checks; retain only allowlisted, sanitized evidence.
set -euo pipefail
out=/tmp/configured-writers-checks
mkdir -p "$out"
{
  printf 'source='; git rev-parse HEAD
  rustc --version
  cargo --version
  pkg-config --modversion modsecurity
  sha256sum /opt/modsecurity-v3.0.17.tar.gz
  printf 'probe_locale=C\nprobe_timezone=:UTC\n'
} > "$out/metadata.txt"
cargo test -p modsec --lib --locked > "$out/lib.txt" 2>&1
cargo test -p modsec --test audit_harness --locked > "$out/audit.txt" 2>&1
cargo run -p modsec --example three_transactions --locked > "$out/example.txt" 2>&1
cargo clippy --workspace --all-targets --locked -- -D warnings > "$out/clippy.txt" 2>&1
cargo +nightly fmt --all -- --check > "$out/fmt.txt" 2>&1
cargo build -p modsec --example configured_writers_garden --locked > "$out/build.txt" 2>&1
c++ -std=c++17 verification/audit-configured-writers/reference.cc $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/configured-writers-reference
private=$(mktemp -d /tmp/configured-writers-receipts.XXXXXX)
python3 verification/audit-configured-writers/run.py "$private" /tmp/configured-writers-reference /workspace/target/debug/examples/configured_writers_garden
python3 verification/audit-configured-writers/check.py "$private" "$out/paired.json" > "$out/paired.txt"
echo 'All configured-writer self-checks passed.'
