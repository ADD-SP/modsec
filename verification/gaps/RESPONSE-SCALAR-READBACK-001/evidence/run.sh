#!/bin/bash
set -u
ROOT=${ROOT:-/tmp/t1673}
E="$ROOT/evidence"
for side in before after; do
 (cd "$ROOT/$side"; git rev-parse HEAD; git status --short; sha256sum Cargo.lock) >"$E/$side-revision.txt" 2>&1
 (cd "$ROOT/$side"; CARGO_TARGET_DIR="$ROOT/target-$side" cargo run --locked -p modsec --example t1673_pair -- "$E") >"$E/$side.stdout" 2>"$E/$side.stderr"
 echo "$side cargo-run=$?" | tee -a "$E/status.txt"
done
g++ -std=c++17 "$E/probe.cc" $(pkg-config --cflags --libs modsecurity) -o "$ROOT/native" >"$E/native-build.stdout" 2>"$E/native-build.stderr"
rc=$?; echo "native-build=$rc" | tee -a "$E/status.txt"
if [ "$rc" -eq 0 ]; then "$ROOT/native" "$E" >"$E/native.stdout" 2>"$E/native.stderr"; echo "native-run=$?" | tee -a "$E/status.txt"; fi
