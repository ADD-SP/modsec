#!/bin/sh
set -eu
if [ "$#" -ne 1 ]; then echo "usage: $0 EXTRACTED_T006_CHECKOUT" >&2; exit 2; fi
checkout=$(cd "$1" && pwd)
script_dir=$(cd "$(dirname "$0")" && pwd)
if [ "$(rustc +1.100.1 --version)" != "rustc 1.100.1 (20ddd0171 2026-11-25)" ] ||
   [ "$(cargo +1.100.1 --version)" != "cargo 1.100.1 (3acc79c0c 2026-11-05)" ] ||
   [ "$(cargo +1.100.1 clippy --version)" != "clippy 0.1.100 (20ddd01716 2026-11-25)" ] ||
   [ "$(rustfmt +nightly-2026-12-12 --version)" != "rustfmt 1.12.0-nightly (cb1dc3302d 2026-12-11)" ]; then
    echo "required toolchain versions are not installed; see lexer-batch README" >&2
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
cargo +1.100.1 test --locked --manifest-path "$tmp/Cargo.toml"
cargo +nightly-2026-12-12 fmt --manifest-path "$tmp/Cargo.toml" -- --check
cargo +1.100.1 clippy --locked --manifest-path "$tmp/Cargo.toml" -- -D warnings

# Executable-level regression: a malformed second record exits nonzero but
# retains the first record's already-written observation on stdout.
cargo +1.100.1 build --locked --manifest-path "$tmp/Cargo.toml"
printf 'first\t6162\nsecond\tgg\n' > "$tmp/malformed.tsv"
set +e
"$tmp/target/debug/lexer-batch" "$tmp/malformed.tsv" > "$tmp/stdout" 2> "$tmp/stderr"
status=$?
set -e
if [ "$status" -eq 0 ] || ! grep -q '^first[[:space:]]end-case$' "$tmp/stdout" || grep -q '^second[[:space:]]' "$tmp/stdout"; then
    echo "malformed second record executable behavior was unexpected (status $status)" >&2
    exit 1
fi

# Exercise an ordinary staged batch and compare the full emitted bytes.
printf 'empty\t\nplain\t6162\n' > "$tmp/normal.tsv"
printf 'empty\tend-case\nplain\ttoken\t0\t2\tdirective\t6162\nplain\tend-case\n' > "$tmp/expected.tsv"
"$tmp/target/debug/lexer-batch" "$tmp/normal.tsv" > "$tmp/normal.out"
if ! cmp -s "$tmp/expected.tsv" "$tmp/normal.out"; then
    echo "normal staged executable output differed from expected bytes" >&2
    exit 1
fi

# On Linux, /dev/full deterministically fails writes with ENOSPC. Exercise the
# actual executable (not only the writer helper) and require failure to escape
# as a nonzero process status. Other platforms may not provide this device.
if [ -c /dev/full ]; then
    printf 'io-failure\t6162\n' > "$tmp/io-failure.tsv"
    set +e
    "$tmp/target/debug/lexer-batch" "$tmp/io-failure.tsv" > /dev/full 2> "$tmp/io-stderr"
    status=$?
    set -e
    if [ "$status" -eq 0 ]; then
        echo "executable reported success after stdout write failure" >&2
        exit 1
    fi
fi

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
ln -s src/lib.rs "$tampered/crates/modsec-syntax/symlink.rs"
if "$script_dir/check.sh" "$tampered" >/dev/null 2>&1; then
    echo "symlinked staged T-006 source was accepted by check" >&2
    exit 1
fi
if "$script_dir/build.sh" "$tampered" "$tampered/cases.tsv" >/dev/null 2>&1; then
    echo "symlinked staged T-006 source was accepted by build" >&2
    exit 1
fi
