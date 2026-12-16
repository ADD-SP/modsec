#!/bin/bash
set -eu
cd "$(dirname "$0")"
for rev in before after; do
 for f in action-boundary-native/fixtures/*.conf; do
  for mode in file text; do
   /tmp/t1722-target-$rev/debug/examples/t1722_pair "$mode" "$PWD/$f" > "rust-raw/$(basename "$f").$rev.$mode.txt" 2> "rust-raw/$(basename "$f").$rev.$mode.stderr"
  done
 done
done
