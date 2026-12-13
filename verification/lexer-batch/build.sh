#!/bin/sh
set -eu
if [ "$#" -ne 2 ]; then echo "usage: $0 EXTRACTED_T006_CHECKOUT CASES.tsv" >&2; exit 2; fi
checkout=$(cd "$1" && pwd)
script_dir=$(cd "$(dirname "$0")" && pwd)
if [ "$(rustc +1.100.1 --version)" != "rustc 1.100.1 (20ddd0171 2026-11-25)" ] ||
   [ "$(cargo +1.100.1 --version)" != "cargo 1.100.1 (3acc79c0c 2026-11-05)" ]; then
    echo "required build toolchain versions are not installed; see lexer-batch README" >&2
    exit 1
fi
expected_revision=ef0dffc82d6ac680745c5335b09d096334155df3
expected_tree=1eed985efe882569eec8c6fcd38cff81796ca450d782fa6fcbbb509a0f2f2af1
if [ -d "$checkout/.git" ] || [ -f "$checkout/.git" ]; then
    actual_revision=$(git -C "$checkout" rev-parse HEAD 2>/dev/null || true)
    if [ "$actual_revision" != "$expected_revision" ]; then
        echo "T-006 revision mismatch: expected $expected_revision, got ${actual_revision:-unavailable}" >&2
        exit 1
    fi
fi
if find "$checkout/crates/modsec-syntax" -type l -print -quit | grep -q .; then
    echo "T-006 staged source must not contain symlinks" >&2
    exit 1
fi
actual_tree=$(cd "$checkout" && find crates/modsec-syntax -type f -print | LC_ALL=C sort | while IFS= read -r file; do sha256sum "$file"; done | sha256sum | cut -d ' ' -f 1)
if [ "$actual_tree" != "$expected_tree" ]; then
    echo "T-006 staged source mismatch: expected $expected_tree, got $actual_tree" >&2
    exit 1
fi
cases=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
mkdir -p "$tmp/src"
cp "$script_dir/src/main.rs" "$tmp/src/main.rs"
cat > "$tmp/Cargo.toml" <<MANIFEST
[package]
name = "lexer-batch"
version = "0.1.0"
edition = "2024"
[dependencies]
modsec-syntax = { path = "$checkout/crates/modsec-syntax" }
MANIFEST
cp "$script_dir/Cargo.lock" "$tmp/Cargo.lock"
cargo +1.100.1 run --locked --manifest-path "$tmp/Cargo.toml" -- "$cases"
