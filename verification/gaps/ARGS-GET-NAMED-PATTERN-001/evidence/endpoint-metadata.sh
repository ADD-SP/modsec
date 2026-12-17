#!/bin/sh
set -eu
E=/tmp/t2122-evidence
{
 for label in before after; do
 echo "$label"; git -C /tmp/t2122-$label rev-parse HEAD
 sha256sum /tmp/t2122-$label/Cargo.lock
 done
 rustc --version; cargo --version; c++ --version | head -n 1
 pkg-config --modversion modsecurity
 sha256sum /opt/modsecurity-v3.0.17.tar.gz
} > "$E/endpoint-paired-versions.txt"
{
 for label in before after; do
 echo "$label"; git -C /tmp/t2122-$label rev-parse HEAD
 git -C /tmp/t2122-$label diff --exit-code
 git -C /tmp/t2122-$label status --porcelain
 sha256sum /tmp/t2122-$label/target/debug/examples/t2122_pair
 done
 sha256sum /tmp/t2122-native
} > "$E/endpoint-build-identity.txt"
