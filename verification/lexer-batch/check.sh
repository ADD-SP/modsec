#!/bin/sh
set -eu
if [ "$#" -ne 1 ]; then echo "usage: $0 EXTRACTED_T006_CHECKOUT" >&2; exit 2; fi
checkout=$(cd "$1" && pwd)
script_dir=$(cd "$(dirname "$0")" && pwd)
expected_revision=ef0dffc82d6ac680745c5335b09d096334155df3
expected_tree=1eed985efe882569eec8c6fcd38cff81796ca450d782fa6fcbbb509a0f2f2af1
if [ -d "$checkout/.git" ] || [ -f "$checkout/.git" ]; then
    actual_revision=$(git -C "$checkout" rev-parse HEAD 2>/dev/null || true)
    if [ "$actual_revision" != "$expected_revision" ]; then
        echo "T-006 revision mismatch: expected $expected_revision, got ${actual_revision:-unavailable}" >&2
        exit 1
    fi
fi
actual_tree=$(cd "$checkout" && find crates/modsec-syntax -type f -print | LC_ALL=C sort | while IFS= read -r file; do sha256sum "$file"; done | sha256sum | cut -d ' ' -f 1)
if [ "$actual_tree" != "$expected_tree" ]; then
    echo "T-006 staged source mismatch: expected $expected_tree, got $actual_tree" >&2
    exit 1
fi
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
cargo test --manifest-path "$tmp/Cargo.toml"
cargo fmt --manifest-path "$tmp/Cargo.toml" -- --check
cargo clippy --manifest-path "$tmp/Cargo.toml" -- -D warnings

# Verify the source pin also rejects modified, non-git staged content.
tampered=$(mktemp -d)
trap 'rm -rf "$tmp" "$tampered"' EXIT HUP INT TERM
cp -R "$checkout/crates" "$tampered/"
printf '\n' >> "$tampered/crates/modsec-syntax/src/lib.rs"
if "$script_dir/check.sh" "$tampered" >/dev/null 2>&1; then
    echo "changed staged T-006 source was accepted" >&2
    exit 1
fi
printf 'empty\t\n' > "$tampered/cases.tsv"
if "$script_dir/build.sh" "$tampered" "$tampered/cases.tsv" >/dev/null 2>&1; then
    echo "build accepted changed staged T-006 source" >&2
    exit 1
fi
