#!/bin/bash
# Offline public API probes; destinations are exclusively owned temporary trees.
set -euo pipefail
export CARGO_NET_OFFLINE=true
out=${1:?expected private output directory}
mkdir -p "$out"
{
  git rev-parse HEAD
  rustc --version
  cargo --version
  cargo +nightly fmt --version
  pkg-config --modversion modsecurity
  sha256sum /opt/modsecurity-v3.0.17.tar.gz
  printf 'TZ=:UTC\nLC_ALL=C\n'
} > "$out/metadata.txt"
probe=crates/modsec/examples/audit_json_sections.rs
test ! -e "$probe"
trap 'rm -f "$probe"' EXIT
cp verification/audit-json-sections/client.rs "$probe"
cargo build -p modsec --example audit_json_sections --example configured_writers_garden --locked > "$out/probe-build.txt" 2>&1
c++ -std=c++17 verification/audit-json-sections/reference.cc $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o "$out/reference"
c++ -std=c++17 verification/audit-configured-writers/reference.cc $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o "$out/writers-reference"
python3 verification/audit-json-sections/compare.py "$out/direct" "$out/reference" target/debug/examples/audit_json_sections | tee "$out/direct-result.txt"
python3 verification/audit-json-sections/configured.py "$out/configured" "$out/writers-reference" target/debug/examples/configured_writers_garden | tee "$out/configured-result.txt"
