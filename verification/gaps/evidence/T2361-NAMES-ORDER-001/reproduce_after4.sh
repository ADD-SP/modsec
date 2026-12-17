#!/bin/bash
set -euo pipefail
checkout=${1:?disposable exact source checkout required}
test "$(git -C "$checkout" rev-parse HEAD)" = 7ae881880c626921e614b2b8b66199eec4a6c5e7
cp /tmp/t2373-pair/client.rs "$checkout/crates/modsec/examples/t2373_pair.rs"
(cd "$checkout"; cargo build --locked -p modsec --example t2373_pair)
python3 /tmp/t2373-pair/run_after.py "$checkout" reproduced-after4-results
python3 /tmp/t2373-pair/analyze.py reproduced-after4-results
# Historical native records are reused, not new native measurements.
