#!/bin/sh
# Execute from a disposable checkout at the requested exact revision, never production.
set -eu
E=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
S=${1:?disposable source checkout}; EXPECTED=${2:?exact endpoint}; STAGE=${3:-before}
test "$(git -C "$S" rev-parse HEAD)" = "$EXPECTED"
cp "$E/client.rs" "$S/crates/modsec/examples/t2268_pair.rs"
c++ -std=c++17 "$E/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$E/../native" > "$E/$STAGE-native-build.log" 2>&1
(cd "$S" && cargo build --locked -p modsec --example t2268_pair) > "$E/$STAGE-build.log" 2>&1
# Do not rerun prepare.py between BEFORE and AFTER; retain physical fixture files.
python3 "$E/run.py" "$STAGE" "$S"
python3 "$E/analyze.py" "$STAGE"
