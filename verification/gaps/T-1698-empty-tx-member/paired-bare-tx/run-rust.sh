#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
fixtures="$here/../t1698-native/fixtures"
for label in prior fixed; do
 work=/tmp/tx-$label
 expected=63cd645f76700a19b2e228406216653e611689d5
 if [[ $label == fixed ]]; then expected=dd97032b62b3e55b0470a334081f8a21de8f07b5; fi
 actual=$(git -C "$work" rev-parse HEAD)
 printf '%s expected=%s actual=%s\n' "$label" "$expected" "$actual" > "$here/raw/$label-revision.txt"
 [[ $actual == "$expected" ]]
 cp "$here/t1698_pair.rs" "$work/crates/modsec/examples/t1698_pair.rs"
 for config in "$fixtures"/*.conf; do
  name=$(basename "$config" .conf)
  printf 'cwd=%q CARGO_TARGET_DIR=%q cargo run --offline --locked -p modsec --example t1698_pair -- %q %q\n' "$work" "/tmp/tx-target-$label" "$config" "$fixtures/transactions.txt" >> "$here/raw/commands.txt"
  set +e
  (cd "$work" && CARGO_TARGET_DIR="/tmp/tx-target-$label" cargo run --offline --locked -p modsec --example t1698_pair -- "$config" "$fixtures/transactions.txt") > "$here/raw/$label-$name.stdout" 2> "$here/raw/$label-$name.stderr"
  status=$?
  set -e
  printf "%s %s exit=%s\n" "$label" "$name" "$status" >> "$here/raw/exit-status.txt"
 done
done
