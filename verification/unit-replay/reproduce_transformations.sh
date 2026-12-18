#!/usr/bin/env bash
# Run from the repository root. No traffic or full-suite engine execution.
set -euo pipefail
out="${1:?usage: reproduce_transformations.sh OUTPUT_DIRECTORY}"
mkdir -p "$out"
out=$(realpath "$out")
exec > >(tee "$out/commands.log") 2>&1
set -x
git rev-parse HEAD
rustc --version
cargo --version
python3 --version
g++ --version
pkg-config --modversion modsecurity
env | sort | grep -E '^(CARGO|RUST|LD_LIBRARY|LANG|LC_)' || true
sha256sum /opt/modsecurity-v3.0.17.tar.gz Cargo.lock \
  /usr/local/lib/libmodsecurity.so.3 \
  /opt/modsecurity-3.0.17/test/unit/unit{,_test}.cc \
  /opt/modsecurity-3.0.17/src/actions/transformations/transformation.cc \
  verification/unit-inventory/{reference_runner.cpp,run_reference.py,sources.json,cases.jsonl} \
  verification/unit-replay/{src/main.rs,transformation_execution.py,test_transformation_execution.py}
cargo build --locked -p modsec-unit-replay
cargo test --locked -p modsec-unit-replay
python3 - <<'PY'
import sys
sys.path.insert(0, 'verification/unit-inventory')
import run_reference
run_reference.build_runner()
PY
cat > "$out/runtime-version.cpp" <<'CPP'
#include <iostream>
#include <modsecurity/modsecurity.h>
int main() { modsecurity::ModSecurity m; std::cout << m.whoAmI() << '\n'; }
CPP
g++ "$out/runtime-version.cpp" -I/usr/local/include -L/usr/local/lib -lmodsecurity \
  -Wl,-rpath,/usr/local/lib -o "$out/runtime-version"
"$out/runtime-version"
ldd /tmp/modsec-reference-runner
TRANSFORM_RUST="$PWD/target/debug/modsec-unit-replay" TRANSFORM_NATIVE=/tmp/modsec-reference-runner \
  python3 -m unittest discover -s verification/unit-replay -p test_transformation_execution.py -v
python3 verification/unit-replay/transformation_execution.py --output "$out/replay" \
  --rust target/debug/modsec-unit-replay --native /tmp/modsec-reference-runner
# Persist synthetic KAT inputs plus the real raw observations as well as assertions.
python3 - "$out" <<'PY'
import json, pathlib, sys
sys.path.insert(0, 'verification/unit-replay')
import transformation_execution as replay
cases = [('lowercase','Pear','pear'), ('trim','  Pear ','Pear'),
         ('hexEncode','Pear','50656172'), ('base64Encode','Pear','UGVhcg=='),
         ('length','','0'), ('lowercase','','')]
rows = []
for name, value, expected in cases:
    case = dict(type='tfn', name=name, input=value, output=expected, ret=0)
    raw = json.dumps([case]).encode()
    row = dict(source='transformations/local-kat.json', ordinal=0, case=case)
    rows.append(replay.execute(row, raw, [str(pathlib.Path('target/debug/modsec-unit-replay').resolve())],
                               ['/tmp/modsec-reference-runner']))
pathlib.Path(sys.argv[1], 'kat-results.json').write_text(json.dumps(rows, indent=2) + '\n')
assert all(x['compatible'] and all(x[s]['output_assertion'] == 'pass' for s in ('rust','native')) for x in rows)
PY
