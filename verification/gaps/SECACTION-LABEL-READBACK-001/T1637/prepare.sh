#!/bin/bash
set -eu
cd "$(dirname "$0")"
# Supply a local repository containing this exact object. No network is used.
repo=${1:-/workspace}
sha=0c12112705c2544e3e5970bd8668045cf10d4122
test ! -e rust-source
mkdir rust-source
git -C "$repo" archive "$sha" | tar -x -C rust-source
cmp Cargo.lock.before rust-source/Cargo.lock
cp rust.rs rust-source/crates/modsec/examples/t1637_pair.rs
printf '%s\n' "$sha" > prepared-revision.txt
