#!/bin/bash
set -euo pipefail
# Usage: bash reproduce.sh /path/to/modsec/repository <exact-sha> before-or-after
root=$(cd "$(dirname "$0")" && pwd)
repo=$1; sha=$2; stage=$3
checkout=$(mktemp -d /tmp/t2363-source.XXXXXX)
rmdir "$checkout"
git -C "$repo" worktree add --detach "$checkout" "$sha"
test "$(git -C "$checkout" rev-parse HEAD)" = "$sha"
cp "$root/clients/paired.rs" "$checkout/crates/modsec/examples/t2363_paired.rs"
c++ -std=c++17 "$root/clients/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$root/native" >"$root/$stage-native-build.log" 2>&1
cargo build -p modsec --example t2363_paired --locked --manifest-path "$checkout/Cargo.toml" >"$root/$stage-rust-build.log" 2>&1
bash "$root/run.sh" "$checkout" "$stage"
python3 "$root/analyze.py" "$stage"
python3 "$root/assert_controls.py" "$stage"
# Leave disposable checkout available for endpoint/source inspection; remove explicitly later.
