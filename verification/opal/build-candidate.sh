#!/bin/sh
set -eu
: "${OPAL_ENGINE_SOURCE:?set OPAL_ENGINE_SOURCE to an authorized engine checkout}"
HERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(mktemp -d)
trap 'rm -rf "$ROOT"' EXIT
mkdir -p "$ROOT/src"
cat >"$ROOT/Cargo.toml" <<EOF
[package]
name="opal-candidate"
version="0.1.0"
edition="2024"
[dependencies]
modsec={path="$OPAL_ENGINE_SOURCE/crates/modsec"}
serde_json="=1.0.145"
EOF
cp "$HERE/candidate.rs" "$ROOT/src/main.rs"
cargo build --manifest-path "$ROOT/Cargo.toml" --release
install -m 755 "$ROOT/target/release/opal-candidate" "${1:-$HERE/opal-candidate}"
