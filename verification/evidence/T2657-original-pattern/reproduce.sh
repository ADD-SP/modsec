#!/usr/bin/env bash
# Run from the repository root in the reference development image.
set -euo pipefail
p="$PWD/verification/evidence/T2657-original-pattern"
out="${1:-/tmp/t2657-reproduction}"
mkdir -p "$out"
example=crates/modsec/examples/t2657_pair.rs
test ! -e "$example"
trap 'rm -f "$example"' EXIT
cp "$p/client.rs" "$example"
cargo build --locked -p modsec --example t2657_pair
c++ -std=c++17 "$p/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/native"
for fixture in altered_addition altered_noaddition altered_literaladdition target_addition target_noaddition target_literaladdition boundary; do
    input=target
    [[ "$fixture" != altered_* ]] || input=altered
    [[ "$fixture" != boundary ]] || input=boundary
    sha256sum "$p/fixtures/$fixture.conf" "$p/fixtures/$input.tsv" > "$out/$fixture.inputs.before"
    "$out/native" "$p/fixtures/$fixture.conf" "$p/fixtures/$input.tsv" > "$out/$fixture.native.stdout" 2> "$out/$fixture.native.stderr"
    target/debug/examples/t2657_pair "$p/fixtures/$fixture.conf" "$p/fixtures/$input.tsv" > "$out/$fixture.rust.stdout" 2> "$out/$fixture.rust.stderr"
    sha256sum "$p/fixtures/$fixture.conf" "$p/fixtures/$input.tsv" > "$out/$fixture.inputs.after"
    diff -u "$out/$fixture.inputs.before" "$out/$fixture.inputs.after"
    grep '^OBS ' "$out/$fixture.native.stdout" > "$out/$fixture.native.obs"
    grep '^OBS ' "$out/$fixture.rust.stdout" > "$out/$fixture.rust.obs"
    diff -u "$out/$fixture.native.obs" "$out/$fixture.rust.obs"
done
set +e
"$out/native" "$p/fixtures/error-empty-update.conf" "$p/fixtures/boundary.tsv" > "$out/error-empty-update.native.stdout" 2> "$out/error-empty-update.native.stderr"
native_status=$?
target/debug/examples/t2657_pair "$p/fixtures/error-empty-update.conf" "$p/fixtures/boundary.tsv" > "$out/error-empty-update.rust.stdout" 2> "$out/error-empty-update.rust.stderr"
rust_status=$?
set -e
test "$native_status" -eq 4
test "$rust_status" -eq 1
printf 'Seven paired fixtures match; both engines reject empty update syntax.\n'
# The incidental malformed-selector native crash is not rerun by this script.
