#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
native=$(mktemp)
trap 'rm -f "$native"' EXIT
g++ -std=c++17 verification/files-host-metadata/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$native"
for ending in lf crlf; do
  echo "CASE=$ending"
  cargo run --locked -q -p modsec --example files_metadata_probe -- \
    verification/files-host-metadata/garden.rules \
    "verification/files-host-metadata/garden-$ending.multipart" \
    'multipart/form-data; boundary=gardenboundary'
  "$native" verification/files-host-metadata/garden.rules \
    "verification/files-host-metadata/garden-$ending.multipart" \
    'multipart/form-data; boundary=gardenboundary'
done
