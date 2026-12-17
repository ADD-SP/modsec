#!/bin/bash
set -euo pipefail
# Extract bundle into /tmp/t2373-pair. Provide clean disposable checkout of
# 2c7f8af223093548a14fee5b52014d17709051e6. Native BEFORE is reused, not rerun.
checkout=${1:?disposable exact source checkout required}
test "$(git -C "$checkout" rev-parse HEAD)" = 2c7f8af223093548a14fee5b52014d17709051e6
cp /tmp/t2373-pair/client.rs "$checkout/crates/modsec/examples/t2373_pair.rs"
(cd "$checkout"; cargo build --locked -p modsec --example t2373_pair)
python3 /tmp/t2373-pair/run_after.py "$checkout" reproduced-after2-results
python3 /tmp/t2373-pair/analyze.py reproduced-after2-results
