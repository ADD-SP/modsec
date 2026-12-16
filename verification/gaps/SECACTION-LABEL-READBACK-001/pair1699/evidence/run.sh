#!/bin/bash
set -eu
root=$(cd "$(dirname "$0")"; pwd)
: > "$root/statuses.tsv"
for kind in current prior; do
 cd "/tmp/pair1699-$kind"
 git rev-parse HEAD > "$root/$kind-sha.txt"
 for f in "$root"/six/*.conf "$root/native-baseline"/fixtures/*.conf; do
  name=$(basename "$f" .conf); input="$root/native-baseline"/input.txt
  [[ "$f" != "$root"/six/* ]] || input="$root/six/input.txt"
  status=0
  CARGO_TARGET_DIR=/tmp/target1699-$kind RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example pair1699 -- "$f" "$input" > "$root/raw-$kind/$name.txt" 2> "$root/raw-$kind/$name.stderr" || status=$?
  printf '%s\t%s\t%s\n' "$kind" "$name" "$status" >> "$root/statuses.tsv"
 done
 for state in absent empty apple; do for update in none constant; do
  name=lifecycle-$state-bare-match-$update; status=0
  CARGO_TARGET_DIR=/tmp/target1699-$kind RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example pair1699 -- "$root/native-baseline/fixtures/$state-bare-match-$update.conf" "$root/native-baseline"/lifecycle-input.txt > "$root/raw-$kind/$name.txt" 2> "$root/raw-$kind/$name.stderr" || status=$?
  printf '%s\t%s\t%s\n' "$kind" "$name" "$status" >> "$root/statuses.tsv"
 done; done
done
for f in "$root"/six/*.conf; do name=$(basename "$f" .conf); status=0
 /tmp/pair1699-native "$f" "$root/six/input.txt" > "$root/raw-native/$name.txt" 2> "$root/raw-native/$name.stderr" || status=$?
 printf 'native\t%s\t%s\n' "$name" "$status" >> "$root/statuses.tsv"
done
