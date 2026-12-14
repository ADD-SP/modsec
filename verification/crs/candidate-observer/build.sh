#!/usr/bin/env bash
set -euo pipefail
if [[ $# -ne 2 ]]; then echo 'usage: build.sh ENGINE_WORKSPACE OUTPUT' >&2; exit 2; fi
[[ -d "$1" ]] || { echo "missing ENGINE_WORKSPACE: $1" >&2; exit 1; }
engine=$(cd "$1" && pwd)
root=$(cd "$(dirname "$0")/.." && pwd)
out=$2
[[ -f "$engine/Cargo.lock" && -f "$engine/crates/modsec/Cargo.toml" ]] || { echo "invalid ENGINE_WORKSPACE: $engine" >&2; exit 1; }
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/src" "$(dirname "$out")"
out=$(cd "$(dirname "$out")" && pwd)/$(basename "$out")
cp "$root/candidate-observer/src/main.rs" "$tmp/src/main.rs"
cp "$engine/Cargo.lock" "$tmp/Cargo.lock"
engine_json=$(python3 -c 'import json,sys; print(json.dumps(sys.argv[1],ensure_ascii=False))' "$engine/crates/modsec")
cat > "$tmp/Cargo.toml" <<EOF2
[workspace]
resolver = "3"

[package]
name = "crs-candidate-observer"
version = "0.1.0"
publish = false
edition = "2024"

[dependencies]
modsec = { path = $engine_json, version = "=0.1.0" }
serde_json = "=1.0.28"
EOF2
cat >> "$tmp/Cargo.lock" <<'EOF2'

[[package]]
name = "crs-candidate-observer"
version = "0.1.0"
dependencies = [
 "modsec",
 "serde_json",
]
EOF2
manifest=(--manifest-path "$tmp/Cargo.toml" --target-dir "$tmp/target")
cargo build --locked "${manifest[@]}"
cargo test --locked "${manifest[@]}"
cargo clippy --locked --all-targets "${manifest[@]}" -- -D warnings
rustfmt +nightly --edition 2024 --check "$tmp/src/main.rs"
cp "$tmp/target/debug/crs-candidate-observer" "$out"
