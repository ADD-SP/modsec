#!/usr/bin/env bash
set -euo pipefail
# Usage: ./reproduce.sh /path/to/modsec/repository
root=$(cd "$(dirname "$0")" && pwd)
repo=${1:?supply repository containing both exact commits}
mkdir -p "$root/build"
for side in before after; do
  case $side in
    before) sha=3abd50c1325fc1f29ebf0ea03e9e2e597548e282;;
    after) sha=5ea708a50eae34745369ec7efa786276f77d8dbc;;
  esac
  test ! -e "$root/build/$side"
  test ! -e "$root/build/target-$side"
  mkdir "$root/build/$side"
  git -C "$repo" archive "$sha" | tar -x -C "$root/build/$side"
  cp "$root/rust-client.rs" "$root/build/$side/crates/modsec/examples/supplement.rs"
  (cd "$root/build/$side" && CARGO_TARGET_DIR="$root/build/target-$side" RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example supplement) >"$root/$side-build.log" 2>&1
 done
c++ -std=c++17 -Wall -Wextra -Werror "$root/native-client.cpp" -o "$root/build/native" $(pkg-config --cflags --libs modsecurity) >"$root/native-build.log" 2>&1
python3 "$root/run.py" >"$root/summary.txt"
python3 "$root/check_and_index.py" >"$root/assertions.log"
(cd "$root/build/after" && CARGO_TARGET_DIR="$root/build/target-after" RUSTFLAGS='-D warnings' cargo test --locked -p modsec --test setvar_assignment_equals) >"$root/after-tests.log" 2>&1
