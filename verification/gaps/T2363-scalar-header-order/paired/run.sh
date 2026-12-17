#!/bin/bash
set -euo pipefail
root=$(cd "$(dirname "$0")" && pwd)
checkout=$1
stage=$2
mkdir -p "$root/$stage"
git -C "$checkout" rev-parse HEAD >"$root/$stage/endpoint.txt"
sha256sum "$root"/inputs/* >"$root/$stage/inputs-before.sha256"
stat -c '%i %n' "$root"/inputs/* >"$root/$stage/inodes-before.txt"
for conf in "$root"/inputs/*.conf; do
 name=$(basename "$conf" .conf)
 "$root/native" "$conf" "$root/inputs/$name.tsv" >"$root/$stage/$name.native.raw" 2>"$root/$stage/$name.native.stderr"
 "$checkout/target/debug/examples/t2363_paired" "$conf" "$root/inputs/$name.tsv" >"$root/$stage/$name.rust.raw" 2>"$root/$stage/$name.rust.stderr"
done
sha256sum "$root"/inputs/* >"$root/$stage/inputs-after.sha256"
stat -c '%i %n' "$root"/inputs/* >"$root/$stage/inodes-after.txt"
cmp "$root/$stage/inputs-before.sha256" "$root/$stage/inputs-after.sha256"
cmp "$root/$stage/inodes-before.txt" "$root/$stage/inodes-after.txt"
