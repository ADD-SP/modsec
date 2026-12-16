#!/usr/bin/env bash
set -u
base=${1:-/tmp/t1743-pair}
manifest=${2:-/tmp/t1743-native-study/fixtures/manifest.tsv}
for v in before after; do
  tree="$base/$v"
  git -C "$tree" rev-parse HEAD > "$base/evidence/$v.sha"
  (cd "$tree"; CARGO_TARGET_DIR="$base/target-$v" RUSTFLAGS='-D warnings' cargo build --locked --offline -p modsec --example t1743_participating_pair) > "$base/evidence/$v.build.stdout" 2> "$base/evidence/$v.build.stderr"
  echo "$?" > "$base/evidence/$v.build.exit"
  if [ "$(cat "$base/evidence/$v.build.exit")" = 0 ]; then
    LC_ALL=C TZ=UTC "$base/target-$v/debug/examples/t1743_participating_pair" "$manifest" > "$base/evidence/$v.stdout" 2> "$base/evidence/$v.stderr"
    echo "$?" > "$base/evidence/$v.exit"
    LC_ALL=C TZ=UTC "$base/target-$v/debug/examples/t1743_participating_pair" "$manifest" --assert-original-no-newline > "$base/evidence/$v.original-assert.stdout" 2> "$base/evidence/$v.original-assert.stderr"
    echo "$?" > "$base/evidence/$v.original-assert.exit"
  fi
done
