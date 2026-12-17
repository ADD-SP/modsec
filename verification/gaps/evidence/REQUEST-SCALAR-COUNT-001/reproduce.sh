#!/usr/bin/env bash
set -eu
# Usage: bash reproduce.sh BEFORE_CHECKOUT AFTER_CHECKOUT [OUTPUT_DIR]
here=$(cd "$(dirname "$0")" && pwd)
out=${3:-"$here/raw"}
mkdir -p "$out"
c++ -std=c++17 "$here/client.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/native" >"$out/native-build.stdout" 2>"$out/native-build.stderr"
for label in before after; do
 if [ "$label" = before ]; then tree=$1; else tree=$2; fi
 cp "$here/client.rs" "$tree/crates/modsec/examples/scalar992.rs"
 (cd "$tree"; cargo run --locked -p modsec --example scalar992 -- "$here/fixtures") >"$out/$label.rust.stdout" 2>"$out/$label.rust.stderr"
 "$out/native" "$here/fixtures" >"$out/$label.native.stdout" 2>"$out/$label.native.stderr"
done
