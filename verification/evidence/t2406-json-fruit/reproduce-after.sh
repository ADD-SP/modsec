#!/bin/bash
set -eu
p=$(cd -- "$(dirname "$0")" && pwd)
checkout=$1
expected=10dce0ad7455d13a64d7257d7d9e52291377a302
actual=$(git -C "$checkout" rev-parse HEAD)
test "$actual" = "$expected"
printf 'verified_sha=%s\n' "$actual"
(cd "$p"; sha256sum -c fixtures.sha256) > "$p/raw/after-fixture-check.log"
client=$(mktemp -d /tmp/t2406-after-client.XXXXXXXX)
trap 'rm -rf "$client"' EXIT
mkdir "$client/src"
cp "$p/rust-after.rs" "$client/src/main.rs"
printf '[package]\nname="json-fruit-after-client"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/crates/modsec"}\n' "$checkout" > "$client/Cargo.toml"
cp "$p/client-after.Cargo.lock" "$client/Cargo.lock"
cargo build --offline --locked --manifest-path "$client/Cargo.toml" > "$p/raw/rust-after-build.log" 2>&1
"$client/target/debug/json-fruit-after-client" "$p" > "$p/raw/rust-after.stdout" 2> "$p/raw/rust-after.stderr"
python3 "$p/compare-after.py"
