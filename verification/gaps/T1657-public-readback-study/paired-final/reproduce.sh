#!/usr/bin/env bash
# Run from any checkout containing both recorded revisions. No offline Cargo resolution.
set -eu
E=$(cd "$(dirname "$0")" && pwd)
REPO=${1:-$PWD}
S=$(mktemp -d /tmp/t1674-reproduce.XXXXXX)
for spec in before:6c277fb9a71819e3cc820b8a91dbf206b28a1928 exact:ffd7ca134e3187fca7e99137a0346541156cbfda fixed:d51ba29276193bb79e4a5955993bed7b2937893d; do
 name=${spec%%:*}; sha=${spec#*:}
 git -C "$REPO" worktree add --detach "$S/$name" "$sha"
 test "$(git -C "$S/$name" rev-parse HEAD)" = "$sha"
 cp "$E/probe.rs" "$S/$name/crates/modsec/examples/t1674_pair.rs"
 (cd "$S/$name"; CARGO_TARGET_DIR="$S/target-$name" RUSTFLAGS="-D warnings" cargo run --locked -p modsec --example t1674_pair -- "$E/shared.conf" "$E/inputs.tsv") >"$E/$name.out" 2>"$E/$name-build.log"
done
c++ -std=c++17 "$E/probe.cpp" $(pkg-config --cflags --libs modsecurity) -o "$S/native" >"$E/native-build.log" 2>&1
"$S/native" "$E/shared.conf" "$E/inputs.tsv" >"$E/native.out" 2>"$E/native.err"
python3 "$E/compare.py" >"$E/comparison.txt"
python3 "$E/check-returns.py" >"$E/returns-summary.txt"
cat "$E/comparison.txt" "$E/returns-summary.txt"
