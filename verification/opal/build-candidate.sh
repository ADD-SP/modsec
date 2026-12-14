#!/bin/sh
set -eu
: "${OPAL_ENGINE_SOURCE:?set OPAL_ENGINE_SOURCE to an authorized engine checkout}"
HERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(mktemp -d)
ENGINE_TARGET=$(mktemp -d)
OPAL_TARGET=$(mktemp -d)
trap 'rm -rf "$ROOT" "$ENGINE_TARGET" "$OPAL_TARGET"' EXIT
CARGO_TARGET_DIR="$ENGINE_TARGET" cargo build --manifest-path "$OPAL_ENGINE_SOURCE/crates/modsec/Cargo.toml" --release --locked
CARGO_TARGET_DIR="$OPAL_TARGET" cargo build --manifest-path "$HERE/Cargo.toml" --release --locked
SERDE_JSON=$(find "$OPAL_TARGET/release" -name 'libserde_json-*.rlib' -print -quit)
MODSEC=$(find "$ENGINE_TARGET/release" -name 'libmodsec.rlib' -o -name 'libmodsec-*.rlib' | head -n 1)
test -n "$SERDE_JSON"
test -n "$MODSEC"
DEP_FLAGS=
for dir in $(find "$ENGINE_TARGET/release" "$OPAL_TARGET/release" -type d -name out); do DEP_FLAGS="$DEP_FLAGS -L dependency=$dir"; done
rustc --edition=2024 -Dwarnings \
  --extern "modsec=$MODSEC" \
  --extern "serde_json=$SERDE_JSON" \
  $DEP_FLAGS \
  "$HERE/candidate.rs" -o "$ROOT/opal-candidate"
install -m 755 "$ROOT/opal-candidate" "${1:-$HERE/opal-candidate}"
