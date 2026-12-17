#!/bin/bash
set -euo pipefail
# Extract the evidence bundle at /tmp/t2373-pair. $1 must be a disposable
# clean source checkout of f9f241da708c6d8f02a1df2ef6fedd42788624cd.
# Native results are intentionally reused from BEFORE, not remeasured.
checkout=${1:?disposable exact AFTER checkout required}
cp /tmp/t2373-pair/client.rs "$checkout/crates/modsec/examples/t2373_pair.rs"
(cd "$checkout"; cargo build --locked -p modsec --example t2373_pair)
python3 /tmp/t2373-pair/run_after.py "$checkout" reproduced-after-results
python3 /tmp/t2373-pair/analyze.py reproduced-after-results
