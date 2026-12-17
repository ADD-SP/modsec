#!/usr/bin/env bash
set -euo pipefail
# Run from the repository root in the Appendix A image. No rules execute.
source_dir="$PWD/verification/gaps/TRANSFORM-MAP-FALLBACK-001"
output_dir="${1:-/tmp/scalar-map-reproduction}"
mkdir -p "$output_dir"
c++ -std=c++17 -I/opt/modsecurity-3.0.17 -I/usr/local/include \
    "$source_dir/native.cc" -L/usr/local/lib -Wl,-rpath,/usr/local/lib \
    -lmodsecurity -o "$output_dir/native"
"$output_dir/native" "$source_dir/ordinary.map" > "$output_dir/native.stdout" 2> "$output_dir/native.stderr"
# Temporary public-API example: no production or reference source changes.
example=crates/modsec/examples/qa_scalar_map.rs
if test -e "$example"; then echo "$example already exists" >&2; exit 2; fi
trap 'rm -f "$example"' EXIT
cp "$source_dir/probe.rs" "$example"
cargo run -p modsec --example qa_scalar_map --locked > "$output_dir/rust.stdout" 2> "$output_dir/rust.stderr"
diff -u "$output_dir/native.stdout" "$output_dir/rust.stdout"
