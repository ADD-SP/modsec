#!/usr/bin/env bash
# Reproduce the complete installed CRS fixture enumeration and projection census.
set -euo pipefail
here=$(cd -- "$(dirname -- "$0")" && pwd)
test_dir=${1:-/opt/owasp-crs-4.31.0/tests/regression/tests}
crs_dir=${2:-/opt/owasp-crs-4.31.0}
expected_scenarios=${3:-5328}
tmpdir=$(mktemp -d "${TMPDIR:-/tmp}/crs-census.XXXXXXXX")
trap 'rm -rf "$tmpdir"' EXIT
cases=$tmpdir/cases.jsonl
stderr=$tmpdir/converter.stderr
manifest=$tmpdir/manifest.jsonl
cargo build --locked --manifest-path "$here/Cargo.toml"
"$here/target/debug/crs-suite-adapter" convert "$test_dir" "$crs_dir" >"$cases" 2>"$stderr"
sed -n 's/^MANIFEST //p' "$stderr" >"$manifest"
python3 "$here/census.py" "$cases" "$manifest" "$expected_scenarios"
