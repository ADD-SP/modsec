#!/usr/bin/env bash
# Run from the extracted evidence directory. Needs the two local Git objects in
# /workspace and the image's locked dependencies; never edits the repository.
set -euo pipefail
here=$(cd -- "$(dirname -- "$0")" && pwd)
repo=${1:-/workspace}
work=$(mktemp -d /tmp/t1727-paired.XXXXXX)
printf 'scratch=%s\n' "$work"
trap 'printf "Preserved scratch sources/targets/results at %s\n" "$work"' EXIT
for side in before after; do
  case "$side" in
    before) sha=dfacc32e2b0af527cafeffe9034b1b0fb4b475dc;;
    after) sha=74d1198e0efc60f70de90d7d597a4d59f6e03486;;
  esac
  mkdir -p "$work/$side"
  git -C "$repo" rev-parse "$sha"
  git -C "$repo" archive "$sha" | tar xf - -C "$work/$side"
  mkdir -p "$work/$side/crates/modsec/examples"
  cp "$here/client.rs" "$work/$side/crates/modsec/examples/t1727_paired.rs"
  (cd "$work/$side"; CARGO_TARGET_DIR="$work/target-$side" RUSTFLAGS='-D warnings' \
    cargo build -p modsec --example t1727_paired --locked --offline \
    > "$work/$side-build.stdout" 2> "$work/$side-build.stderr")
  "$work/target-$side/debug/examples/t1727_paired" "$here/t1727-native/shared.conf" "$here/t1727-native/inputs.tsv" \
    > "$here/$side.stdout" 2> "$here/$side.stderr"
  (cd "$work/$side"; CARGO_TARGET_DIR="$work/target-$side" RUSTFLAGS='-D warnings' \
    cargo clippy -p modsec --example t1727_paired --locked --offline --no-deps -- -D warnings \
    > "$work/$side-clippy.stdout" 2> "$work/$side-clippy.stderr")
done
rustfmt +nightly --edition 2024 --check "$here/client.rs"
python3 "$here/verify_endpoints.py" "$work" "$repo"
python3 "$here/compare.py"
python3 "$here/selftest.py"
# Native raw results are reused, not an archived executable. To rebuild native
# separately, review t1727-native/run.sh; it recompiles public native.cpp.
