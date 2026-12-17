#!/bin/bash
set -euo pipefail
root=$(cd "$(dirname "$0")" && pwd)
repo=${1:?local source Git repository required}
sha=${2:-744339cd8fa68411fada54b3e7f713096baa0a3f}
output=${3:-rerun}
case "$output" in *[!a-zA-Z0-9_-]*|'') echo 'invalid output directory' >&2; exit 2;; esac
if ! test -d "$root/baseline/.git"; then git clone --quiet --shared --no-checkout "$repo" "$root/baseline"; fi
git -C "$root/baseline" checkout --quiet --detach "$sha"
test "$(git -C "$root/baseline" rev-parse HEAD)" = "$sha"
test -z "$(git -C "$root/baseline" status --porcelain)"
mkdir -p "$root/$output" "$root/reference"
c++ -std=c++17 "$root/reference.cc" $(pkg-config --cflags --libs modsecurity) -o "$root/reference-client" > "$root/reference/build.log" 2>&1
CARGO_TARGET_DIR="$root/target" cargo build --manifest-path "$root/client/Cargo.toml" --offline --locked > "$root/$output/build.log" 2>&1
while read -r casefile; do
 "$root/reference-client" "$root/inputs/$casefile" "$root/inputs/transactions.tsv" > "$root/reference/${casefile%.conf}.txt"
 "$root/target/debug/audit-default-pairs" "$root/inputs/$casefile" "$root/inputs/transactions.tsv" > "$root/$output/${casefile%.conf}.txt"
done < "$root/inputs/cases.txt"
python3 "$root/compare.py" "$output" > "$root/$output-summary.txt"
