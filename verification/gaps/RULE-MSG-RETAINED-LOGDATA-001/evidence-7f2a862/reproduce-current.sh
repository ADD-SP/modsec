#!/bin/bash
set -euo pipefail
# First run reproduce.sh in a fresh environment. Then run this script.
cd /tmp/t1645-measure
test ! -e /tmp/t1645-current
test ! -e /tmp/t1645-target-current
mkdir /tmp/t1645-current
git -C "${REPO:-/workspace}" archive 7f2a8629ef6f39d35b029b8905914f0137b96acd | tar -x -C /tmp/t1645-current
cp client.rs /tmp/t1645-current/crates/modsec/examples/t1645_measure.rs
(cd /tmp/t1645-current && CARGO_TARGET_DIR=/tmp/t1645-target-current RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example t1645_measure) > raw/build-current.log 2>&1
python3 current.py > checked-current.txt
