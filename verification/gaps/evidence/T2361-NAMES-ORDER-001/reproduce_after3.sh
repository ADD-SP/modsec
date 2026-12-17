#!/bin/bash
set -euo pipefail
# Extract bundle into /tmp/t2373-pair. Provide clean disposable checkout of
# 8b860c568c674a63ed326bb38b2f633df1509c80. Native BEFORE is reused, not rerun.
checkout=${1:?disposable exact source checkout required}
test "$(git -C "$checkout" rev-parse HEAD)" = 8b860c568c674a63ed326bb38b2f633df1509c80
cp /tmp/t2373-pair/client.rs "$checkout/crates/modsec/examples/t2373_pair.rs"
(cd "$checkout"; cargo build --locked -p modsec --example t2373_pair)
python3 /tmp/t2373-pair/run_after.py "$checkout" reproduced-after3-results
python3 /tmp/t2373-pair/analyze.py reproduced-after3-results
