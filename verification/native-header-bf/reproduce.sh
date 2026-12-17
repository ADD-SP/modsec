#!/bin/sh
set -eu
# Sources and inputs are preserved at /tmp/t2157-paired. Reference audit files append;
# remove ONLY these synthetic outputs before deliberately repeating reference.
cd /tmp/t2157-paired
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o native
for parts in ABZ AFZ ABFZ AZ; do
 rm -f raw/native-$parts.audit
 ./native inputs/$parts.conf inputs/transactions.tsv > raw/native-$parts.txt 2>&1
done
# CHECKOUT must be a disposable checkout of the intended measured SHA.
: "${CHECKOUT:=/tmp/t2157-paired/before-src}"
: "${STAGE:=before}"
mkdir -p "$CHECKOUT/crates/modsec/examples"
cp rust.rs "$CHECKOUT/crates/modsec/examples/paired_headers.rs"
CARGO_TARGET_DIR=/tmp/t2157-paired/target cargo build --locked -p modsec --example paired_headers --manifest-path "$CHECKOUT/Cargo.toml" > raw/rust-$STAGE-build.log 2>&1
for parts in ABZ AFZ ABFZ AZ; do
 mkdir -p raw/$STAGE-$parts
 ./target/debug/examples/paired_headers inputs/$parts.conf inputs/transactions.tsv raw/$STAGE-$parts > raw/rust-$STAGE-$parts.txt 2>&1
done
python3 compare.py "$STAGE"
