#!/bin/sh
set -eu
if [ "$#" -ne 2 ]; then echo "usage: $0 EXTRACTED_T006_CHECKOUT CASES.tsv" >&2; exit 2; fi
checkout=$(cd "$1" && pwd)
cases=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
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
cargo run --manifest-path "$tmp/Cargo.toml" -- "$cases"
