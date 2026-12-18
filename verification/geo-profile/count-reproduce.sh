#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
test "$(pkg-config --modversion modsecurity)" = 3.0.17
echo 'f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50  /opt/modsecurity-v3.0.17.tar.gz' | sha256sum --check
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
g++ -std=c++17 -Wall -Wextra -Werror verification/geo-profile/count-native.cpp $(pkg-config --cflags --libs modsecurity) -o "$work/native"
"$work/native" > "$work/native.raw" 2> "$work/native.stderr"
cargo run -p modsec --locked --offline --example geo_count_profile > "$work/rust.raw" 2> "$work/rust.stderr"
diff -u verification/geo-profile/count-native.raw "$work/native.raw"
diff -u verification/geo-profile/count-native.stderr "$work/native.stderr"
diff -u verification/geo-profile/count-rust.raw "$work/rust.raw"
grep '^target ' "$work/rust.stderr" > "$work/errors"
diff -u verification/geo-profile/count-rust.stderr "$work/errors"
# The measured single-selector slice only. Union differences are retained, NOT passed.
grep -vE '^(load|eval) [34] ' "$work/native.raw" > "$work/native.single"
grep -vE '^(load|eval) [34] ' "$work/rust.raw" > "$work/rust.single"
diff -u "$work/native.single" "$work/rust.single"
# Known answers and negative controls validate counting/presence, not just Geo misses.
grep -Fx 'eval 0 6 0 1 1 409' "$work/native.raw"
grep -Fx 'eval 0 6 3 1 0 200' "$work/native.raw"
grep -Fx 'eval 1 5 3 1 1 409' "$work/native.raw"
grep -Fx 'eval 2 1 3 1 1 409' "$work/native.raw"
grep -Fx 'eval 0 0 0 1 0 200' "$work/native.raw"
