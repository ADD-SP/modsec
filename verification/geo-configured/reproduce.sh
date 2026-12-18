#!/usr/bin/env bash
# Only fixture records, numeric literal addresses and local files; no resolver.
set -euo pipefail
cd "$(dirname "$0")/../.."
test "$(pkg-config --modversion modsecurity)" = 3.0.17
echo 'f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50  /opt/modsecurity-v3.0.17.tar.gz' | sha256sum --check
tar xOf /opt/modsecurity-v3.0.17.tar.gz modsecurity-v3.0.17/test/test-cases/data/GeoIP2-City-Test.mmdb | cmp - crates/modsec/tests/fixtures/geo-city.mmdb
out=${1:-/tmp/geo-configured}
mkdir -p "$out"
c++ -std=c++17 verification/geo-configured/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native"
cargo build -p modsec --example geo_configured_profile --offline --locked
for format in mmdb missing text geoip; do
  case "$format" in
    mmdb) path=/opt/modsecurity-3.0.17/test/test-cases/data/GeoIP2-City-Test.mmdb ;;
    missing) path=/inert/missing-local-db ;;
    text) path=verification/geo-profile/baseline.conf ;;
    geoip) path=/opt/modsecurity-3.0.17/test/test-cases/data/geo/GeoIPCity.dat ;;
  esac
  "$out/native" "$path" > "$out/native-$format.raw" 2> "$out/native-$format.stderr"
  cargo run -q -p modsec --example geo_configured_profile --offline --locked -- "$path" > "$out/rust-$format.raw" 2> "$out/rust-$format.stderr"
done
# Known answer and negative controls guard against a replay that only loads.
grep -q 'VALUE \[200.249.12.31\] PHASE 1 DENY 1 STATUS 409' "$out/native-mmdb.raw"
grep -q 'CITY=\[Recife\]' "$out/native-mmdb.raw"
grep -q 'VALUE \[192.0.2.1\] PHASE 1 DENY 0 STATUS 200' "$out/native-mmdb.raw"
diff -u "$out/native-mmdb.raw" "$out/rust-mmdb.raw"
grep -q 'LOAD 0' "$out/native-missing.raw"
grep -q 'LOAD 0' "$out/rust-missing.raw"
grep -q 'LOAD 0' "$out/rust-geoip.raw"
echo 'PASS configured MMDB paired output; GeoIP backend remains HELD'
