#!/bin/sh
set -eu
# Restore this source-only evidence directory at /tmp/t2201-pair (fixtures preexist).
# SOURCE_REPO is a local authorized modsec Git repository containing BASE.
BASE=7f4af0d951bcc483472c7a8b067d15ef70ee73d9
SOURCE_REPO=${SOURCE_REPO:-/workspace}
git clone --shared --no-checkout "$SOURCE_REPO" /tmp/t2201-before
git -C /tmp/t2201-before checkout --detach "$BASE"
test "$(git -C /tmp/t2201-before rev-parse HEAD)" = "$BASE"
cp /tmp/t2201-pair/client.rs /tmp/t2201-before/crates/modsec/examples/t2201_pair.rs
c++ -std=c++17 /tmp/t2201-pair/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2201-pair/native
cargo build --locked --manifest-path /tmp/t2201-before/Cargo.toml -p modsec --example t2201_pair
python3 /tmp/t2201-pair/run.py before /tmp/t2201-before
# AFTER, once exact production checkpoint is provided: create another disposable
# clone at that SHA, copy this SAME client source, source-build locked, then
# python3 /tmp/t2201-pair/run.py after /tmp/t2201-after
# Do NOT rerun generate.py between endpoints or paired consumers.
