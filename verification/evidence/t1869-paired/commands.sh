#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(git -C "$HERE" rev-parse --show-toplevel)"
BASE_SHA=68004842b952cd1e899bf5acdd670fe30ef3293b
EXPECTED_LIB_SHA=9ff6adf6b10809c35759356b17b7cc8c170ff6b39aa0caba0b7a00154de8eb11
HEAD_SHA="$(git -C "$REPO" rev-parse HEAD)"
[[ -z "$(git -C "$REPO" status --porcelain)" ]] || { echo "checkout must be clean" >&2; exit 2; }
git -C "$REPO" merge-base --is-ancestor "$BASE_SHA" "$HEAD_SHA" || { echo "task base is not an ancestor of checkout" >&2; exit 2; }
[[ "$(git -C "$REPO" rev-parse "$BASE_SHA^{commit}")" == "$BASE_SHA" ]] || { echo "baseline commit unavailable" >&2; exit 2; }
[[ "$(sha256sum "$REPO/crates/modsec/src/lib.rs" | cut -d' ' -f1)" == "$EXPECTED_LIB_SHA" ]] || { echo "current production source hash mismatch" >&2; exit 2; }
TMP="$(mktemp -d "${TMPDIR:-/tmp}/t1869-replay.XXXXXXXX")"
trap 'rm -rf "$TMP"' EXIT
B="$TMP/build"
mkdir -p "$B/before" "$B/after" "$HERE/raw"
git -C "$REPO" archive "$BASE_SHA" | tar -x -C "$B/before"
# The after build is sourced from this exact clean checkout, verified above.
git -C "$REPO" archive "$HEAD_SHA" | tar -x -C "$B/after"
python3 "$HERE/src/generate.py"
c++ -std=c++17 "$HERE/src/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$B/native" > "$HERE/raw/native-build.stdout" 2> "$HERE/raw/native-build.stderr"
for rev in before after; do
 mkdir -p "$B/$rev/crates/modsec/examples"
 cp "$HERE/src/rust.rs" "$B/$rev/crates/modsec/examples/ancestry_evidence.rs"
 cargo build --manifest-path "$B/$rev/Cargo.toml" -p modsec --example ancestry_evidence --locked --offline > "$HERE/raw/rust-$rev-build.stdout" 2> "$HERE/raw/rust-$rev-build.stderr"
done
T1869_BUILD_DIR="$B" python3 "$HERE/src/run.py" > "$HERE/raw/run-summary.stdout" 2> "$HERE/raw/run-summary.stderr"
python3 "$HERE/src/validate.py"
