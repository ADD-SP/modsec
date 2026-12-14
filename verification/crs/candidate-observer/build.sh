#!/bin/sh
set -eu
if [ "$#" -ne 2 ]; then echo 'usage: build.sh ENGINE_WORKSPACE OUTPUT' >&2; exit 2; fi
if [ ! -d "$1" ]; then echo "missing ENGINE_WORKSPACE: $1" >&2; exit 1; fi
engine=$(cd "$1" && pwd)
out=$2
[ -f "$engine/Cargo.lock" ] && [ -f "$engine/crates/modsec/Cargo.toml" ] || { echo "invalid ENGINE_WORKSPACE: $engine" >&2; exit 1; }
cargo build --locked --manifest-path "$engine/Cargo.toml" -p modsec
root=$(cd "$(dirname "$0")/.." && pwd)
cargo build --locked --manifest-path "$root/Cargo.toml"
serde=$(find "$root/target/debug" -name 'libserde_json-*.rlib' -print -quit)
[ -n "$serde" ] || { echo 'locked serde_json rlib missing' >&2; exit 1; }
extra=; for d in $(find "$engine/target/debug/build" "$root/target/debug/build" -type d -name out); do extra="$extra -L dependency=$d"; done
flags="--edition=2024 -D warnings $root/candidate-observer/src/main.rs --extern modsec=$engine/target/debug/libmodsec.rlib --extern serde_json=$serde -L dependency=$engine/target/debug/deps -L dependency=$root/target/debug/deps $extra"
rustc $flags -o "$out"
rustc --test $flags -o "${out}.tests"
clippy-driver $flags --emit=metadata -o /dev/null
clippy-driver --test $flags --emit=metadata -o /dev/null
rustfmt +nightly --check --edition=2024 "$root/candidate-observer/src/main.rs"
"${out}.tests"
