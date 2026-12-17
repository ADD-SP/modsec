#!/bin/sh
# Run from the repository root. Synthetic local public-API examples only.
set -eu
case "${1:-exact}" in exact|original|reduced) mode=${1:-exact};; *) exit 2;; esac
evidence=verification/gaps/TEXT-FORM-HOST-READBACK-001
mkdir -p /tmp/t2557
cp "$evidence/$mode.rules.conf" /tmp/t2557/rules.conf
cp "$evidence/$mode.body.txt" /tmp/t2557/body.txt
if [ "$mode" = reduced ]; then client=reduced; else client=original; fi
example=crates/modsec/examples/t2557_readback.rs
test ! -e "$example"
trap 'rm -f "$example"' EXIT
cp "$evidence/$client.readback.rs" "$example"
cargo run -p modsec --example t2557_readback --locked --offline > /tmp/t2557/actual.rust.stdout
c++ -std=c++17 "$evidence/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2557/native
/tmp/t2557/native > /tmp/t2557/actual.native.stdout
cmp "$evidence/$mode.rust.stdout" /tmp/t2557/actual.rust.stdout
cmp "$evidence/$mode.native.stdout" /tmp/t2557/actual.native.stdout
if [ "$mode" = exact ]; then cmp /tmp/t2557/actual.rust.stdout /tmp/t2557/actual.native.stdout; fi
