#!/bin/bash
# Run from this evidence directory; creates a NEW private root, not overwrite evidence.
set -euo pipefail
E=$(pwd)
ROOT=$(mktemp -d /tmp/t2395-author-reproduce.XXXXXX)
chmod 700 "$ROOT"
mkdir -p "$ROOT/inputs" "$ROOT/clients/rust/src" "$ROOT/before"
cp "$E/clients/native.cpp" "$ROOT/clients/"
cp "$E/clients/rust/src/main.rs" "$ROOT/clients/rust/src/"
python3 "$E/create_inputs.py" "$ROOT"
git clone -q --shared --no-checkout /workspace "$ROOT/before-source"
git -C "$ROOT/before-source" checkout -q --detach 6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21
test "$(git -C "$ROOT/before-source" rev-parse HEAD)" = 6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21
cat >"$ROOT/clients/rust/Cargo.toml" <<EOF
[package]
name = "fruit-audit-author-pair"
version = "0.0.0"
edition = "2024"
[dependencies]
modsec = { path = "$ROOT/before-source/crates/modsec" }
EOF
cp "$ROOT/before-source/Cargo.lock" "$ROOT/clients/rust/Cargo.lock"
cargo build --manifest-path "$ROOT/clients/rust/Cargo.toml" --offline >"$ROOT/before/rust-build-lock-root.txt" 2>&1
cargo build --manifest-path "$ROOT/clients/rust/Cargo.toml" --offline --locked >"$ROOT/before/rust-build-locked.txt" 2>&1
c++ -std=c++17 "$ROOT/clients/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$ROOT/native" >"$ROOT/before/native-build.txt" 2>&1
"$ROOT/native" "$ROOT" >"$ROOT/before/native-public.txt" 2>"$ROOT/before/native-stderr.txt"
mv "$ROOT"/native-*.log "$ROOT/before/"
"$ROOT/clients/rust/target/debug/fruit-audit-author-pair" "$ROOT" "$ROOT/before" >"$ROOT/before/rust-public.txt" 2>"$ROOT/before/rust-stderr.txt"
python3 "$E/compare.py" "$ROOT" "$ROOT/before"
python3 "$E/assert_before.py" "$ROOT" >"$ROOT/before/assertions.txt"
printf 'Evidence root: %s\n' "$ROOT"
