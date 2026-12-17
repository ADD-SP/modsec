#!/bin/sh
# Run on a disposable clean checkout of the endpoint selected below.
# before: c41bda30222d195c86e58476e6587fd3bf2c23b8
# after: c0ae1b9c4b753bf11c59e8435e60e4c86197291f (final); earlier AFTER b535c3a retained in report
set -eu
SOURCE=$(realpath "$1")
STAGE=${2:-after}
case "$STAGE" in before) CLIENT=rust-before.rs;; after) CLIENT=rust.rs;; *) exit 2;; esac
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$ROOT"
mkdir -p /tmp/t2317-pairs
sha256sum -c inputs.sha256
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2317-pairs/native
cp "$CLIENT" "$SOURCE/crates/modsec/examples/t2317_pair.rs"
(cd "$SOURCE"; CARGO_TARGET_DIR=/tmp/t2317-pairs/target cargo build --locked -p modsec --example t2317_pair)
python3 run.py "replay-$STAGE"
python3 compare.py "replay-$STAGE"
