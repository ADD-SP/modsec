#!/usr/bin/env bash
# Local ordinary isolated UNIT component checks only. Never replay prior pairs.
set -euo pipefail
out="$(realpath -m "${1:?usage: reproduce_residual_operators.sh OUTPUT_DIRECTORY}")"
mkdir -p "$out"
exec > >(tee "$out/commands.log") 2>&1
set -x
git rev-parse HEAD
rustc --version
cargo --version
python3 --version
pkg-config --modversion modsecurity libpcre2-8
sha256sum Cargo.lock /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so.3
python3 - <<'PY'
import json, os
keys = ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'CARGO_BUILD_TARGET', 'CARGO_TARGET_DIR', 'RUSTUP_TOOLCHAIN', 'LANG', 'LC_ALL')
print(json.dumps({k: os.environ[k] for k in keys if k in os.environ}, sort_keys=True))
PY
cargo build --offline --locked -p modsec
cargo build --offline --locked -p modsec-unit-replay
cargo test --offline --locked -p modsec --lib --features verification-components
cargo test --offline --locked -p modsec --doc --features verification-components
cargo test --offline --locked -p modsec --test phase1 --test label_semantics
cargo test --offline --locked -p modsec-unit-replay
cargo clippy --offline --locked -p modsec -p modsec-unit-replay --all-targets -- -D warnings
cargo +nightly fmt --all -- --check
python3 -m unittest discover -s verification/unit-replay -p 'test_*operators.py' -v
g++ -std=c++17 -Wall -Wextra -Werror -Wno-unused-parameter \
  -isystem /opt/modsecurity-3.0.17 -isystem /opt/modsecurity-3.0.17/test/common -isystem /usr/local/include \
  verification/unit-replay/paired_operators_native.cpp \
  /opt/modsecurity-3.0.17/test/common/custom_debug_log.cc \
  -L/usr/local/lib -lmodsecurity -Wl,-rpath,/usr/local/lib -o "$out/native"
python3 verification/unit-replay/residual_operators.py --output "$out/replay" \
  --rust target/debug/modsec-unit-replay --native "$out/native"
python3 - "$out" <<'PY'
import base64, json, pathlib, sys
sys.path.insert(0, 'verification/unit-replay')
import paired_operators as pair
out = pathlib.Path(sys.argv[1])
# Separate synthetic normal/boundary/error controls, not official coverage.
cases = [('validateByteRange', 'A', '65,xxx,66', 0),
         ('validateByteRange', 'B', '65,xxx,66', 1),
         ('validateByteRange', '', '', 0),
         ('validateByteRange', 'A', '65-90', 0),
         ('validateByteRange', 'a', '65-90', 1),
         ('validateByteRange', 'A', '256', 1),
         ('validateByteRange', 'A', '90-65', 1),
         ('validateByteRange', '\\x00\\xff', '0-255', 0),
         ('geoLookup', '', 'linen cotton', 0),
         ('geoLookup', 'ordinary', 'cloth', 0)]
rows = []
for i, (name, inp, param, ret) in enumerate(cases):
    meta = dict(source='synthetic/ordinary-residual-controls.json',
                original_ordinal_zero_based=i, source_sha256=None)
    case = dict(type='op', name=name, input=inp, param=param, ret=ret)
    rows.append(pair.execute(meta, case, [str(pathlib.Path('target/debug/modsec-unit-replay').resolve())], [str(out / 'native')]))
(out / 'kat-results.json').write_text(json.dumps(rows, indent=2) + '\n')
assert all(r['compatible'] is True and all(r[s]['boolean_assertion'] == 'pass' for s in ('native', 'rust')) for r in rows)
# Faults fail before factory/init/evaluation. Never use invalid native paths.
faults = []
for request in [b'bad\n', b'zz\t00\n']:
    result = pair.invoke([str(out / 'native')], request)
    faults.append(dict(request_base64=base64.b64encode(request).decode(), **result))
(out / 'fault-results.json').write_text(json.dumps(faults, indent=2) + '\n')
assert all(r['returncode'] == 2 and not base64.b64decode(r['stdout_base64']) for r in faults)
PY
