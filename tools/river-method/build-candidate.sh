#!/bin/sh
# Build against a caller-selected native engine checkout without modifying this workspace.
set -eu
if [ "$#" -ne 2 ]; then echo 'usage: build-candidate.sh MODSEC_CRATE_DIR OUTPUT' >&2; exit 2; fi
crate=$(cd "$1" && pwd)
out=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cat > "$tmp/Cargo.toml" <<MANIFEST
[package]
name = "river-candidate"
version = "0.1.0"
edition = "2024"
[workspace]
[dependencies]
modsec = { path = "$crate" }
MANIFEST
cp "$crate/../../Cargo.lock" "$tmp/Cargo.lock"
mkdir "$tmp/src"
cp "$(dirname "$0")/adapters/candidate.rs" "$tmp/src/main.rs"
# Resolve only the new path-dependent adapter package offline. Do not run
# `cargo generate-lockfile`: it would discard the engine's pinned versions.
# Verify that resolution did not change the engine's third-party package set.
python3 - "$crate/../../Cargo.lock" "$tmp/Cargo.lock" <<'PY'
import sys, tomllib

def third_party(path):
    with open(path, "rb") as f:
        lock = tomllib.load(f)
    return {(p["name"], p["version"], p.get("source"))
            for p in lock["package"] if p.get("source", "").startswith("registry+")}

before, after = map(third_party, sys.argv[1:])
if before != after:
    raise SystemExit("offline adapter resolution changed the locked third-party package set")
PY
cargo build --manifest-path "$tmp/Cargo.toml" --offline --target-dir "$tmp/resolve-target"
cargo build --manifest-path "$tmp/Cargo.toml" --locked --release --target-dir "$tmp/target"
cp "$tmp/target/release/river-candidate" "$out"
