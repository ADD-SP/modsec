#!/bin/sh
set -eu
if [ "$#" -ne 1 ]; then echo "usage: $0 EXTRACTED_T006_CHECKOUT" >&2; exit 2; fi
checkout=$(cd "$1" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
mkdir -p "$tmp/src"
cp "$(dirname "$0")/src/main.rs" "$tmp/src/main.rs"
cat > "$tmp/Cargo.toml" <<MANIFEST
[package]
name = "lexer-batch"
version = "0.1.0"
edition = "2024"
[dependencies]
modsec-syntax = { path = "$checkout/crates/modsec-syntax" }
MANIFEST
cargo test --manifest-path "$tmp/Cargo.toml"
cargo fmt --manifest-path "$tmp/Cargo.toml" -- --check
cargo clippy --manifest-path "$tmp/Cargo.toml" -- -D warnings
