#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
out=${1:-/tmp/geo-selectors}
mkdir -p "$out"
test "$(pkg-config --modversion modsecurity)" = 3.0.17
c++ -std=c++17 verification/geo-selectors/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native"
cargo build -p modsec --example geo_selector_profile --offline --locked
index=0
for target in GEO geo:city 'GEO|!GEO:COUNTRY_CODE' 'GEO|!GEO:CITY' 'GEO:CITY|!GEO:CITY' 'GEO|!GEO' GEO:UNKNOWN; do
  index=$((index+1))
  "$out/native" crates/modsec/tests/fixtures/geo-city.mmdb "$target" > "$out/native-$index.raw" 2> "$out/native-$index.stderr"
  cargo run -q -p modsec --example geo_selector_profile --offline --locked -- crates/modsec/tests/fixtures/geo-city.mmdb "$target" > "$out/rust-$index.raw" 2> "$out/rust-$index.stderr"
  diff -u "$out/native-$index.raw" "$out/rust-$index.raw"
done
grep -q 'TX:name=\[GEO:CITY\]' "$out/native-1.raw"
grep -q 'VALUE \[192.0.2.1\] PHASE 1 DENY 0 STATUS 200' "$out/native-1.raw"
grep -q 'VALUE \[200.249.12.31\] PHASE 1 DENY 0 STATUS 200' "$out/native-4.raw"
echo 'PASS: seven selectors, six local fixture-only transactions each; identity and negative controls'
