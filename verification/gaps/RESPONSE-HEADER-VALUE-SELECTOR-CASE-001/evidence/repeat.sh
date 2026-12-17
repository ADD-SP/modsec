#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
/tmp/hpc-reference "$PWD/evidence" > evidence/cpp.repeat.raw 2>evidence/cpp.repeat.stderr
cargo run --locked -p modsec --example hpc_after -- "$PWD/evidence" > evidence/rust.repeat.raw 2>evidence/rust.repeat.stderr
cmp evidence/cpp.raw evidence/cpp.repeat.raw
cmp evidence/rust.raw evidence/rust.repeat.raw
python3 evidence/compare.py > evidence/summary.txt
