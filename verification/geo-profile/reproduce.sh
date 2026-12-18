#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
test "$(pkg-config --modversion modsecurity)" = 3.0.17
echo 'f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50  /opt/modsecurity-v3.0.17.tar.gz' | sha256sum --check
for file in src/operators/geo_lookup.cc src/utils/geo_lookup.cc src/parser/seclang-parser.yy src/parser/seclang-scanner.ll test/test-cases/data/GeoIP2-City-Test.mmdb test/test-cases/data/geo/GeoIPCity.dat; do
    tar xOf /opt/modsecurity-v3.0.17.tar.gz "modsecurity-v3.0.17/$file" | cmp - "/opt/modsecurity-3.0.17/$file"
done
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for client in native investigate; do
    g++ -std=c++17 -Wall -Wextra -Werror "verification/geo-profile/$client.cpp" $(pkg-config --cflags --libs modsecurity) -o "$work/$client"
done
"$work/native" > "$work/paired-native.raw" 2> "$work/native-version.txt"
cargo run -p modsec --locked --offline --example geo_profile > "$work/paired-rust.raw"
diff -u verification/geo-profile/paired-native.raw "$work/paired-native.raw"
diff -u "$work/paired-native.raw" "$work/paired-rust.raw"
"$work/investigate" > "$work/investigate.raw" 2> "$work/investigate.stderr"
for path in /tmp/geo-profile-no-such-db /dev/null /opt/modsecurity-3.0.17/test/test-cases/data/GeoIP2-City-Test.mmdb /opt/modsecurity-3.0.17/test/test-cases/data/geo/GeoIPCity.dat; do
    "$work/investigate" "$path" >> "$work/investigate.raw" 2>> "$work/investigate.stderr"
done
diff -u verification/geo-profile/investigate.raw "$work/investigate.raw"
diff -u verification/geo-profile/investigate.stderr "$work/investigate.stderr"
# Explicit known answers: positive / negative controls and absent-candidate guard.
grep -Fx 'eval 3 0 1 1 409' "$work/paired-native.raw"
grep -Fx 'eval 4 0 1 0 200' "$work/paired-native.raw"
grep -Fx 'eval 1 3 1 0 200' "$work/paired-native.raw"
