#!/bin/bash
set -eu
root=$(cd "$(dirname "$0")" && pwd)
repo=${1:-/workspace}
sha=ac74f74f78a5bd4de095d31cc8f9892cebbfdd24
worktree=/tmp/pair1699-fixed
# Use a disposable detached checkout; do not alter the caller's working tree.
git -C "$repo" worktree add --detach "$worktree" "$sha"
mkdir -p "$worktree/crates/modsec/examples" "$root/raw-fixed"
cp "$root/pair1699.rs" "$worktree/crates/modsec/examples/pair1699.rs"
: > "$root/fixed-statuses.tsv"
run_one() {
  local name=$1 config=$2 input=$3 status=0
  (cd "$worktree" && CARGO_TARGET_DIR=/tmp/target1699-fixed RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example pair1699 -- "$config" "$input") > "$root/raw-fixed/$name.txt" 2> "$root/raw-fixed/$name.stderr" || status=$?
  printf '%s\t%s\n' "$name" "$status" >> "$root/fixed-statuses.tsv"
}
for config in "$root"/six/*.conf "$root"/native-baseline/fixtures/*.conf; do
  name=$(basename "$config" .conf)
  input="$root/native-baseline/input.txt"
  [[ "$config" != "$root"/six/* ]] || input="$root/six/input.txt"
  run_one "$name" "$config" "$input"
done
for state in absent empty apple; do
  for update in none constant; do
    name="lifecycle-$state-bare-match-$update"
    run_one "$name" "$root/native-baseline/fixtures/$state-bare-match-$update.conf" "$root/native-baseline/lifecycle-input.txt"
  done
done
git -C "$worktree" rev-parse HEAD > "$root/fixed-sha.txt"
printf 'captured %s Rust invocations at %s\n' "$(wc -l < "$root/fixed-statuses.tsv")" "$(cat "$root/fixed-sha.txt")"
