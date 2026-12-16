#!/bin/sh
# Run from the unpacked archive root; use a local repository containing both SHAs.
set -eu
REPO=${1:?local product repository path required}
ROOT=$(pwd)
mkdir -p before after evidence/raw
for version in before after; do
  case $version in
    before) revision=40053c237bb0751ea4a1d1b4020f764e2fd68432;;
    after) revision=eb2212d7cb3381b229becab2b18a5de501148d6a;;
  esac
  git -C "$REPO" cat-file -e "$revision^{commit}"
  git -C "$REPO" archive "$revision" | tar xf - -C "$version"
  cp evidence/client.rs "$version/crates/modsec/examples/t1745_measure.rs"
  MEASURE_REVISION=$revision CARGO_TARGET_DIR="$ROOT/target-$version" RUSTFLAGS='-D warnings' \
    cargo build --offline --locked -p modsec --example t1745_measure --manifest-path "$ROOT/$version/Cargo.toml" \
    > "evidence/raw/build-$version.stdout" 2> "evidence/raw/build-$version.stderr"
done
python3 evidence/run-paired.py > evidence/raw/run-paired.stdout 2> evidence/raw/run-paired.stderr
python3 evidence/normalize.py > evidence/raw/normalize.stdout 2> evidence/raw/normalize.stderr
# Native observations are reused, not rerun. To reproduce native separately,
# inspect t1745-native/client.cpp, compile it with the recorded pkg-config flags,
# then run the exact argv in t1745-native/commands.json from t1745-native/.
