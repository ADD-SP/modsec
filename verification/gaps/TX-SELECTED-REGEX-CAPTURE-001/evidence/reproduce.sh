#!/bin/bash
set -eu
# Usage: bash reproduce.sh /path/to/product/git-repo before BASE_SHA
# AFTER: bash reproduce.sh /path/to/product/git-repo after EXACT_PRODUCTION_SHA
ROOT=$(cd -- "$(dirname -- "$0")" && pwd)
REPO=$1 LABEL=$2 SHA=$3
SOURCE="$ROOT/source-$LABEL"
git clone --shared --no-checkout "$REPO" "$SOURCE"
git -C "$SOURCE" checkout --detach "$SHA"
test "$(git -C "$SOURCE" rev-parse HEAD)" = "$SHA"
cp "$ROOT/client.rs" "$SOURCE/crates/modsec/examples/t2092_pair.rs"
cargo build --locked -p modsec --example t2092_pair --manifest-path "$SOURCE/Cargo.toml" >"$ROOT/$LABEL-rust-build.stdout" 2>"$ROOT/$LABEL-rust-build.stderr"
if [ "$LABEL" = before ]; then
 c++ -std=c++17 "$ROOT/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$ROOT/native" >"$ROOT/native-build.stdout" 2>"$ROOT/native-build.stderr"
fi
python3 "$ROOT/run.py" "$LABEL" "$SOURCE/target/debug/examples/t2092_pair"
