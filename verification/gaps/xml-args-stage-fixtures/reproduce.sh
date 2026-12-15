#!/bin/sh
set -eu
cd "$(dirname "$0")"
repo_root=$(git rev-parse --show-toplevel)
rust_tmp=$(mktemp)
rust_capture=$(mktemp)
client=$(mktemp)
trap 'rm -f "$rust_tmp" "$rust_capture" "$client"' EXIT HUP INT TERM
python3 make_fixtures.py
python3 check_reference.py > reference-provenance.reproduced.txt
g++ -std=c++17 -O2 -Wall -Wextra client.cc $(pkg-config --cflags --libs modsecurity) -o "$client"
# The exact original input path was /tmp/t1185-native/<kind>-<mode>.
# After extraction elsewhere this script intentionally uses its current absolute path.
for stem in xml-On xml-OnlyArgs form-On form-OnlyArgs json-On json-OnlyArgs; do
 "$client" "$(pwd)/$stem" > "$stem.reproduced.txt" 2> "$stem.reproduced.stderr.txt"
done
# The retained Rust trace is intentionally the On-mode permanent regression only.
# Keep build noise out of the comparison and verify it from the checked-in test.
(cd "$repo_root" && cargo test -p modsec --locked --test request_fields xml_projected_arguments_survive_later_phases_and_host_readback -- --nocapture) > "$rust_tmp" 2>&1
sed -n '/^running 1 test$/,$p' "$rust_tmp" > "$rust_capture"
diff -u rust.raw.txt "$rust_capture"
