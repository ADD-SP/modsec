#!/bin/bash
set -euo pipefail
# Extract bundle at /tmp/t2373-pair. Supply a disposable source checkout as $1.
checkout=${1:?disposable source checkout required}
cp /tmp/t2373-pair/client.rs "$checkout/crates/modsec/examples/t2373_pair.rs"
c++ -std=c++17 -Wall -Wextra /tmp/t2373-pair/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2373-pair/native
(cd "$checkout"; cargo build --locked -p modsec --example t2373_pair)
python3 /tmp/t2373-pair/run.py "$checkout" reproduced-results
python3 /tmp/t2373-pair/analyze.py reproduced-results
