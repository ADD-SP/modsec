#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
out=${1:-/tmp/geo-pattern-count}
mkdir -p "$out"
test "$(pkg-config --modversion modsecurity)" = 3.0.17
echo 'f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50  /opt/modsecurity-v3.0.17.tar.gz' | sha256sum --check
for file in src/utils/geo_lookup.cc src/variables/geo.h src/variables/variable.h src/parser/seclang-parser.yy src/parser/seclang-scanner.ll; do
  tar xOf /opt/modsecurity-v3.0.17.tar.gz "modsecurity-v3.0.17/$file" | cmp - "/opt/modsecurity-3.0.17/$file"
done
tar xOf /opt/modsecurity-v3.0.17.tar.gz modsecurity-v3.0.17/test/test-cases/data/GeoIP2-City-Test.mmdb | cmp - crates/modsec/tests/fixtures/geo-city.mmdb
c++ -std=c++17 verification/geo-pattern-count/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native"
cargo build -p modsec --example geo_pattern_count_profile --offline --locked
index=0
while IFS=$'\t' read -r target operand operator; do
  index=$((index+1))
  "$out/native" crates/modsec/tests/fixtures/geo-city.mmdb "$target" "$operand" "${operator:-@streq}" >"$out/native-$index.raw" 2>"$out/native-$index.stderr"
  cargo run -q -p modsec --example geo_pattern_count_profile --offline --locked -- crates/modsec/tests/fixtures/geo-city.mmdb "$target" "$operand" "${operator:-@streq}" >"$out/rust-$index.raw" 2>"$out/rust-$index.stderr"
  diff -u "$out/native-$index.raw" "$out/rust-$index.raw"
done <verification/geo-pattern-count/cases.tsv
# Known answer, no-record and rejection controls must all be observed.
grep -q 'TX:name=\[GEO:CITY\]' "$out/native-1.raw"
grep -q 'TX:value=\[7\]' "$out/native-12.raw"
grep -q 'TX:name=\[GEO:regex(country)\]' "$out/native-16.raw"
grep -q 'VALUE \[192.0.2.1\] BODY_RETURN 1 DENY 0 STATUS 200' "$out/native-1.raw"
grep -q 'LOAD 0' "$out/native-30.raw"
echo "PASS: $index selector/operand pairs; identical load/phase/intervention/field/action readbacks"
