#!/bin/sh
# Run from an unpacked evidence directory; clean Rust source checkout is argument 1.
set -eu
SOURCE=$(realpath "$1")
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$ROOT"
sha256sum -c inputs.sha256
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2317-pairs/native
cp rust.rs "$SOURCE/crates/modsec/examples/t2317_pair.rs"
(cd "$SOURCE"; CARGO_TARGET_DIR=/tmp/t2317-pairs/target cargo build --locked -p modsec --example t2317_pair)
python3 run.py replay
python3 compare.py replay
