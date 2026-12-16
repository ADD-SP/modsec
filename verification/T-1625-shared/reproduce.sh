#!/bin/sh
set -eu
repo=$(cd "$1" && pwd)
scratch=${2:-/tmp/T1625-h64-fresh}
evidence=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
sha=64da63200c984edbe9c368ea14f8c0e01b602eed
test ! -e "$scratch"
mkdir -p "$scratch/client/src" "$scratch/raw/GET" "$scratch/raw/POST"
git -C "$repo" worktree add --detach "$scratch/tree" "$sha"
test "$(git -C "$scratch/tree" rev-parse HEAD)" = "$sha"
test -z "$(git -C "$scratch/tree" status --porcelain)"
cp "$evidence/endpoint/client/src/main.rs" "$scratch/client/src/main.rs"
printf '[package]\nname="t1625-public"\nversion="0.1.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/tree/crates/modsec"}\n' "$scratch" > "$scratch/client/Cargo.toml"
cp "$evidence/endpoint/client/Cargo.lock" "$scratch/client/Cargo.lock"
CARGO_TARGET_DIR="$scratch/target" cargo build --manifest-path "$scratch/client/Cargo.toml" --locked --offline > "$scratch/rust-build.log" 2>&1
g++ -std=c++17 "$evidence/endpoint/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$scratch/native" > "$scratch/native-build.log" 2>&1
(cd "$evidence" && sha256sum -c fixture-digests.sha256) > "$scratch/fixtures-check.log"
for method in GET POST; do
 for f in "$evidence"/fixtures/*.conf; do
  sha256sum "$f" >> "$scratch/consumed.sha256"
  "$scratch/native" "$f" "$method" > "$scratch/raw/$method/$(basename "$f").native.txt" 2>&1
  "$scratch/target/debug/t1625-public" "$f" "$method" > "$scratch/raw/$method/$(basename "$f").corrected.txt" 2>&1
  sha256sum "$f" >> "$scratch/consumed.sha256"
 done
done
set +e
CARGO_TARGET_DIR="$scratch/target" cargo test --manifest-path "$scratch/tree/Cargo.toml" -p modsec --test quoted_setvar_comma --test setvar_unquoted_apostrophes --locked --offline > "$scratch/regression.log" 2>&1
status=$?
printf '%s\n' "$status" > "$scratch/regression-exit.txt"
set -e
CARGO_TARGET_DIR="$scratch/target" cargo test --manifest-path "$scratch/tree/Cargo.toml" -p modsec --test setvar_unquoted_apostrophes --locked --offline > "$scratch/apostrophe-regression.log" 2>&1
# Normalization is separate from raw records; normalize.py resolves raw/ relative to itself.
cp "$evidence/endpoint/normalize.py" "$scratch/normalize.py"
python3 "$scratch/normalize.py" > "$scratch/normalization.log"

mkdir -p "$scratch/fixture-check"
cp "$evidence/endpoint/fixture-check/missing-final-apostrophe.conf" "$scratch/fixture-check/"
f="$scratch/fixture-check/missing-final-apostrophe.conf"
sha256sum "$f" > "$scratch/fixture-check/digests.sha256"
"$scratch/native" "$f" > "$scratch/fixture-check/native.txt" 2>&1
"$scratch/target/debug/t1625-public" "$f" > "$scratch/fixture-check/current.txt" 2>&1
