#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
fixture="$root/verification/documentation-prefix-width"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
g++ -std=c++17 -I/opt/modsecurity-3.0.17 "$fixture/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$work/native"
"$work/native" "$fixture/cases.txt" > "$work/native.out"
mkdir "$work/src"
cp "$fixture/rust.rs" "$work/src/main.rs"
cp "$fixture/cases.txt" "$work/src/cases.txt"
cat > "$work/Cargo.toml" <<MANIFEST
[package]
name = "documentation-prefix-client"
version = "0.0.0"
edition = "2024"
[dependencies]
modsec = { path = "$root/crates/modsec", features = ["verification-components"] }
MANIFEST
cp "$fixture/client.lock" "$work/Cargo.lock"
cargo run --offline --locked --manifest-path "$work/Cargo.toml" > "$work/rust.out"
cat "$work/native.out" "$work/rust.out"
tail -n +2 "$work/native.out" > "$work/native.rows"
diff -u "$work/native.rows" "$work/rust.out"
