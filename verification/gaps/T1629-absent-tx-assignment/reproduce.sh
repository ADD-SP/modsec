#!/usr/bin/env bash
set -eu
# Run from an extracted source-only bundle; argument is a local repository with both exact commits.
cd "$(dirname "$0")"
ROOT=$PWD
REPO=${1:-/workspace}
mkdir -p products/before products/after targets/before targets/after raw
for spec in before:70b67677794283ddb61deb30f851e4f80b63e4b0 after:27e5693adf0db832eaf7e3f6e2248fa21067128d; do
 side=${spec%%:*}; sha=${spec#*:}
 git -C "$REPO" cat-file -e "$sha^{commit}"
 git -C "$REPO" archive "$sha" | tar -x -C "products/$side"
 cargo build --offline --locked --manifest-path "clients/rust-$side/Cargo.toml" --target-dir "$ROOT/targets/$side" >"raw/rust-$side-locked-build.log" 2>&1
 done
c++ -std=c++17 clients/native.cpp $(pkg-config --cflags --libs modsecurity) -o native >raw/native-build.log 2>&1
for f in fixtures/*.conf; do
 label=$(basename "$f" .conf)
 ./native "$ROOT/$f" >"raw/native-$label.out" 2>"raw/native-$label.err"
 for side in before after; do
  "targets/$side/debug/t1629-pair" "$ROOT/$f" >"raw/rust-$side-$label.out" 2>"raw/rust-$side-$label.err"
 done
done
python3 summarize.py >summary.txt
