#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
d=verification/files-host-metadata
python3 "$d/fixtures.py"
g++ -std=c++17 "$d/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/files-metadata-native
cargo build --locked -p modsec --example files_metadata_probe
: > "$d/native.stdout"
: > "$d/rust-after.stdout"
for body in "$d"/*.body; do
    echo "CASE $(basename "$body")" >> "$d/native.stdout"
    /tmp/files-metadata-native "$d/probe.rules" "$body" 'multipart/form-data; boundary=fruit' >> "$d/native.stdout"
    echo "CASE $(basename "$body")" >> "$d/rust-after.stdout"
    target/debug/examples/files_metadata_probe "$d/probe.rules" "$body" 'multipart/form-data; boundary=fruit' host >> "$d/rust-after.stdout"
done
sed 's/SecRequestBodyAccess On/SecRequestBodyAccess Off/' "$d/probe.rules" > /tmp/files-metadata-off.rules
/tmp/files-metadata-native /tmp/files-metadata-off.rules "$d/ordinary.body" 'multipart/form-data; boundary=fruit' > "$d/native-off.stdout"
target/debug/examples/files_metadata_probe /tmp/files-metadata-off.rules "$d/ordinary.body" 'multipart/form-data; boundary=fruit' host > "$d/rust-off.stdout"
/tmp/files-metadata-native "$d/probe.rules" "$d/ordinary.body" 'multipart/form-data' > "$d/native-missing-boundary.stdout"
target/debug/examples/files_metadata_probe "$d/probe.rules" "$d/ordinary.body" 'multipart/form-data' host > "$d/rust-missing-boundary.stdout"
: > "$d/native-off-status.stdout"
: > "$d/rust-off-status.stdout"
for name in ordinary incomplete; do
    echo "CASE $name" >> "$d/native-off-status.stdout"
    /tmp/files-metadata-native "$d/off-status.rules" "$d/$name.body" 'multipart/form-data; boundary=fruit' >> "$d/native-off-status.stdout"
    echo "CASE $name" >> "$d/rust-off-status.stdout"
    target/debug/examples/files_metadata_probe "$d/off-status.rules" "$d/$name.body" 'multipart/form-data; boundary=fruit' host >> "$d/rust-off-status.stdout"
done
