#!/bin/bash
set -euo pipefail
SRC=$(cd "$(dirname "$0")" && pwd)
REPO=${1:-/workspace}
test "$(git -C "$REPO" rev-parse HEAD)" = a09488ffe0153d7484e77bfb760b746310c759e0
cd "$REPO"
RUN=$(mktemp -d /tmp/fruit-phase2.XXXXXXXX)
chmod 700 "$RUN"
echo "$RUN" > "$SRC/last-run-path.txt"
mkdir "$RUN/out"
{
 git -C "$REPO" rev-parse HEAD
 pkg-config --modversion modsecurity
 pkg-config --cflags --libs modsecurity
 g++ --version | head -1
 rustc --version
 cargo --version
 sha256sum /opt/modsecurity-v3.0.17.tar.gz
 uname -sm
} > "$SRC/versions.txt"
g++ -std=c++17 "$SRC/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$RUN/native" > "$RUN/cpp-build.log" 2>&1
cargo build --manifest-path "$REPO/Cargo.toml" -p modsec --locked --target-dir "$RUN/target" > "$RUN/rust-build.log" 2>&1
LIBDIRS=()
while IFS= read -r d; do LIBDIRS+=(-L "dependency=$d"); done < <(find "$RUN/target/debug" -type d \( -name out -o -name deps \))
rustc --edition=2024 "$SRC/rust.rs" --extern modsec="$RUN/target/debug/libmodsec.rlib" "${LIBDIRS[@]}" -o "$RUN/rust" > "$RUN/client-build.log" 2>&1
python3 "$SRC/execute.py" "$SRC" "$RUN"
python3 "$SRC/normalize.py" "$SRC" "$RUN"
echo "Run complete: $RUN"
