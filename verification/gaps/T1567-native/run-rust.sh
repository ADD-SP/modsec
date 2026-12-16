#!/bin/sh
set -eu
cd "$(dirname "$0")"
# No native execution or fixture regeneration. Input paths point to archived physical fixtures.
for side in request response; do
 for t in none lowercase; do
  c=$side-$t
  /tmp/t1567-rust-target/debug/examples/t1567_probe "$PWD/$c.conf" "$PWD/fixtures.tsv" "$side" > "rust-$c.raw" 2> "rust-$c.stderr"
 done
done
for c in original-response.conf original-lower.conf original-request.conf original-request-lower.conf; do
 /tmp/t1567-rust-target/debug/examples/t1567_probe "$PWD/$c" "$PWD/original-cases.tsv" original > "rust-$c.raw" 2> "rust-$c.stderr"
done
/tmp/t1567-rust-target/debug/examples/t1567_probe "$PWD/original-minimal-response.conf" "$PWD/original-minimal.tsv" original > rust-original-minimal.raw 2> rust-original-minimal.stderr
