#!/bin/sh
# Run inside the extracted evidence directory. REPO is a local checkout with both commits.
# No network; no product/source modification in REPO. Only scratch example addition.
set -eu
REPO=${REPO:-/workspace}
BASE=f457f99a5c80714e79eedddd9388f4ca477da492
AFTER=aee5982567b869e572a7759b9f623faaaeebbec1
EVIDENCE=$(pwd)
mkdir -p /tmp/t1718-repos
for rev in before after; do
 case "$rev" in before) sha=$BASE;;after) sha=$AFTER;;esac
 # For replay use fresh /tmp/t1718-repos/{before,after}; git archive supplies exact source.
 mkdir -p /tmp/t1718-repos/$rev
 git -C "$REPO" archive "$sha" | tar -x -C /tmp/t1718-repos/$rev
 git -C /tmp/t1718-repos/$rev init -q
 git -C /tmp/t1718-repos/$rev fetch -q --no-tags "$REPO" "$sha"
 git -C /tmp/t1718-repos/$rev reset --mixed FETCH_HEAD > /dev/null
 git -C /tmp/t1718-repos/$rev rev-parse HEAD
 cp rust_consumer.rs /tmp/t1718-repos/$rev/crates/modsec/examples/t1718_scratch.rs
 (cd /tmp/t1718-repos/$rev; CARGO_TARGET_DIR=/tmp/t1718-target-$rev RUSTFLAGS='-D warnings' cargo build --locked --offline -p modsec --example t1718_scratch) >rust-build-$rev.stdout 2>rust-build-$rev.stderr
 printf '%s build=0\n' "$rev"
done
mkdir -p /tmp/t1718
# Reuse restored fixture bytes at the exact recorded native input spelling.
ln -sfn "$EVIDENCE/fixtures" /tmp/t1718/fixtures
python3 rust_run.py >rust-run.status
python3 rust_compare.py >rust-compare.status 2>rust-compare.stderr
# Native raw and normalized evidence are reused unchanged; do not run commands.sh
# unless intentionally replaying native in a fresh supplied reference environment.
