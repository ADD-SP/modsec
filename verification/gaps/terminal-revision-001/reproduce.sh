#!/usr/bin/env bash
# Local synthetic public-API comparison; no network or oracle modifications.
set -euo pipefail
cd "$(dirname "$0")/../../.."
out=${1:-/tmp/terminal-revision-output}
mkdir -p "$out"
python3 verification/gaps/terminal-revision-001/generate.py
pkg-config --modversion modsecurity >"$out/native-version.txt"
g++ -std=c++17 verification/gaps/terminal-revision-001/native.cpp \
    $(pkg-config --cflags --libs modsecurity) -o "$out/native"
"$out/native" /tmp/rev-fixtures/*.conf >"$out/native.out" 2>"$out/native.err"
example=crates/modsec/examples/terminal_revision_probe.rs
test ! -e "$example"
trap 'rm -f "$example"' EXIT
cp verification/gaps/terminal-revision-001/rust.rs "$example"
CARGO_NET_OFFLINE=true cargo run --locked -p modsec --example terminal_revision_probe \
    -- /tmp/rev-fixtures/*.conf >"$out/rust.out" 2>"$out/rust-build.log"
python3 verification/gaps/terminal-revision-001/check.py "$out/native.out" "$out/rust.out"
if "$out/native" /tmp/terminal-revision-missing-fixture.conf >"$out/native-fault.out" 2>&1; then
    echo 'native client failed missing-file control' >&2; exit 1
fi
if CARGO_NET_OFFLINE=true cargo run --locked -p modsec --example terminal_revision_probe \
    -- /tmp/terminal-revision-missing-fixture.conf >"$out/rust-fault.out" 2>&1; then
    echo 'Rust client failed missing-file control' >&2; exit 1
fi
echo 'Both missing-file controls failed as required'
