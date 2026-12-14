#!/bin/sh
set -eu
: "${MODSEC_SOURCE:?set MODSEC_SOURCE to an independent engine checkout}"
root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
parent=${SLATE_CANDIDATE_BUILD:-"${TMPDIR:-/tmp}/slate-candidate"}
mkdir -p "$parent"
tmp=$(mktemp -d "$parent/build.XXXXXXXX")
mkdir -p "$tmp/src"
cp "$root/candidate.Cargo.lock" "$tmp/Cargo.lock"
cp "$root/candidate.rs" "$tmp/src/main.rs"
cat >"$tmp/Cargo.toml" <<EOF
[package]
name = "slate-candidate-adapter"
version = "0.1.0"
edition = "2024"
publish = false
[dependencies]
modsec = { version = "=0.1.0", path = "$MODSEC_SOURCE/crates/modsec" }
serde_json = "=1.0.28"
EOF
cargo build --locked --manifest-path "$tmp/Cargo.toml" --target-dir "$tmp/target"
cargo clippy --locked --manifest-path "$tmp/Cargo.toml" --target-dir "$tmp/target" --all-targets -- -D warnings
rustfmt +nightly --edition 2024 --check "$root/candidate.rs"
printf '%s\n' "$tmp/target/debug/slate-candidate-adapter"
