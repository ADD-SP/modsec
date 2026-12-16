#!/bin/bash
set -eu
cd "$(dirname "$0")"
# Supply a local repository containing this exact object. No network is used.
repo=${1:-/workspace}
sha=9460bee1618cca085341bba2ec56f869aa583b5d
test ! -e rust-source
mkdir rust-source
git -C "$repo" archive "$sha" | tar -x -C rust-source
cmp Cargo.lock.before rust-source/Cargo.lock
cp rust.rs rust-source/crates/modsec/examples/t1637_pair.rs
printf '%s\n' "$sha" > prepared-revision.txt
