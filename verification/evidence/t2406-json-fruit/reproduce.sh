#!/bin/bash
set -eu
# All audit destinations must remain newly created private disposable scratch.
# Copy this source-only directory into a NEW directory, then run here.
p=$(cd -- "$(dirname "$0")" && pwd)
checkout=$1
expected=$2
actual=$(git -C "$checkout" rev-parse HEAD)
test "$actual" = "$expected"
printf 'verified_sha=%s\n' "$actual"
chmod 700 "$p"
python3 "$p/generate.py"
# Preserve retained records: only invoke on a fresh reproduction copy.
test ! -e "$p/raw/native-AZ.audit"
test ! -e "$p/raw/native-ACEZ.audit"
client=$(mktemp -d /tmp/t2406-client.XXXXXXXX)
trap 'rm -rf "$client"' EXIT
mkdir "$client/src"
g++ -std=c++17 "$p/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$client/native" >"$p/raw/native-build.log" 2>&1
"$client/native" "$p" >"$p/raw/native.stdout" 2>"$p/raw/native.stderr"
cp "$p/rust-before.rs" "$client/src/main.rs"
printf '[package]\nname="json-fruit-client"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/crates/modsec"}\n' "$checkout" > "$client/Cargo.toml"
cp "$checkout/Cargo.lock" "$client/Cargo.lock"
cargo build --offline --manifest-path "$client/Cargo.toml" >"$p/raw/rust-before-client-resolve.log" 2>&1
cargo build --offline --locked --manifest-path "$client/Cargo.toml" >"$p/raw/rust-before-client-build.log" 2>&1
"$client/target/debug/json-fruit-client" "$p" >"$p/raw/rust-before.stdout"
python3 "$p/normalize.py" before
