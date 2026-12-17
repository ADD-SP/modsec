#!/bin/bash
# Extract source archive under /tmp/t2375-pairs first; Include uses that absolute path.
set -eu
checkout=$1
destination=$2
p=/tmp/t2375-pairs
mkdir -p "$destination"
git -C "$checkout" rev-parse HEAD > "$destination/rust-endpoint.txt"
git -C "$checkout" status --porcelain > "$destination/initial-status.txt"
cp "$p/client.rs" "$checkout/crates/modsec/examples/probe2375.rs"
(cd "$checkout"; cargo build --locked -p modsec --example probe2375) > "$destination/rust-build.log" 2>&1
target=$(cargo metadata --manifest-path "$checkout/Cargo.toml" --no-deps --format-version 1 | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
c++ -std=c++17 -Wall -Wextra -Werror "$p/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$destination/native" > "$destination/native-build.log" 2>&1
for f in "$p"/fixtures/*.conf; do
 [ "$(basename "$f")" = included-invalid.conf ] && continue
 name=$(basename "$f" .conf)
 "$target/debug/examples/probe2375" "$f" "$p/inputs.tsv" > "$destination/$name.rust.stdout" 2> "$destination/$name.rust.stderr"
 "$destination/native" "$f" "$p/inputs.tsv" > "$destination/$name.native.stdout" 2> "$destination/$name.native.stderr"
done
