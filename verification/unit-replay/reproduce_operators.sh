#!/usr/bin/env bash
# Offline ordinary local fixtures only. Inherit the operator's Cargo settings.
set -euo pipefail
out="$(realpath -m "${1:?usage: reproduce_operators.sh OUTPUT_DIRECTORY}")"
mkdir -p "$out"
exec > >(tee "$out/commands.log") 2>&1
set -x
git rev-parse HEAD
rustc --version
cargo --version
python3 --version
g++ --version
pkg-config --modversion modsecurity libpcre2-8
grep -E '^(GEOIP|MAXMIND)_(FOUND|VERSION|CFLAGS)=' /opt/modsecurity-3.0.17/config.log
python3 - <<'PY'
import json, os
# No credentials, arbitrary environment, machine identifiers, or host metadata.
keys = ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'CARGO_BUILD_TARGET', 'CARGO_TARGET_DIR', 'RUSTUP_TOOLCHAIN', 'LANG', 'LC_ALL')
print(json.dumps({k: os.environ[k] for k in keys if k in os.environ}, sort_keys=True))
PY
sha256sum /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so.3 \
  Cargo.lock /opt/modsecurity-3.0.17/test/unit/unit{,_test}.cc \
  verification/unit-inventory/{sources.json,cases.jsonl} \
  verification/unit-replay/{paired_operators.py,paired_operators_native.cpp,src/paired_operators.rs}
python3 - "$out" <<'PYCODE'
import hashlib, json, pathlib, sys, tarfile
root = pathlib.Path('/opt/modsecurity-3.0.17')
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as archive:
    members = {m.name.split('/', 1)[1]: m for m in archive.getmembers() if '/' in m.name and m.isfile()}
    paths = ['test/unit/unit.cc', 'test/unit/unit_test.cc', 'test/common/modsecurity_test_context.h', 'test/common/custom_debug_log.cc']
    paths += ['test/test-cases/secrules-language-tests/operators/op/pmFromFile-01.dat']
    paths += [str(p.relative_to(root)) for p in (root / 'src/operators').glob('*.cc')]
    rows = []
    for path in paths:
        actual, original = (root / path).read_bytes(), archive.extractfile(members[path]).read()
        rows.append(dict(path=path, source_sha256=hashlib.sha256(actual).hexdigest(),
                         archive_sha256=hashlib.sha256(original).hexdigest(), equal=actual == original))
pathlib.Path(sys.argv[1], 'pristine-source-check.json').write_text(json.dumps(rows, indent=2) + '\n')
assert all(row['equal'] for row in rows)
PYCODE
cargo build --offline --locked -p modsec-unit-replay
cargo test --offline --locked -p modsec-unit-replay
cargo clippy --offline --locked -p modsec-unit-replay --all-targets -- -D warnings
cargo +nightly fmt --all -- --check
g++ -std=c++17 -Wall -Wextra -Werror -Wno-unused-parameter \
  -isystem /opt/modsecurity-3.0.17 -isystem /opt/modsecurity-3.0.17/test/common -isystem /usr/local/include \
  verification/unit-replay/paired_operators_native.cpp \
  /opt/modsecurity-3.0.17/test/common/custom_debug_log.cc \
  -L/usr/local/lib -lmodsecurity -Wl,-rpath,/usr/local/lib -o "$out/native"
cat > "$out/version.cpp" <<'CPP'
#include <modsecurity/modsecurity.h>
#include <iostream>
int main() { modsecurity::ModSecurity engine; std::cout << engine.whoAmI() << '\n'; }
CPP
g++ "$out/version.cpp" -lmodsecurity -o "$out/version"
"$out/version"
ldd "$out/native"
python3 -m unittest discover -s verification/unit-replay -p test_paired_operators.py -v
python3 verification/unit-replay/build_source_snapshot.py \
  /opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests "$out/sources.json"
python3 verification/unit-replay/paired_operators.py --source-snapshot "$out/sources.json" \
  --output "$out/replay" --rust target/debug/modsec-unit-replay --native "$out/native"
python3 - "$out" <<'PY'
import json, pathlib, sys
sys.path.insert(0, 'verification/unit-replay')
import paired_operators as pair
out = pathlib.Path(sys.argv[1])
cases = [('streq', 'pear', 'pear', 1, 0, ''), ('streq', 'plum', 'pear', 0, 0, ''),
         ('geoLookup', '', '', 0, 0, ''),
         ('geoLookup', '127.0.0.1', '', 0, 0, ''),
         ('ipMatch', '127.0.0.1', '127.0.0.0/8', 1, 0, ''),
         ('verifyCC', '18', '(1)(8)', 1, 1, '18'),
         ('verifyCC', '19', '[0-9]{2}', 0, 1, ''),
         ('rx', 'pear', '(pear)', 1, 1, 'pear'),
         ('rxGlobal', 'pear plum', 'p[a-z]+', 1, 1, 'pear'),
         ('verifyssn', '', r'\\d{3}-?\\d{2}-?\\d{4}', 0, 0, ''),
         ('verifycpf', '', '[0-9]+', 0, 0, ''),
         ('verifysvnr', '', '[0-9]+', 0, 0, '')]
rows = []
for ordinal, (name, inp, param, ret, capture, output) in enumerate(cases):
    case = dict(type='op', name=name, input=inp, param=param, ret=ret, capture=capture, output=output)
    meta = dict(source='synthetic/local-functional-kat.json', original_ordinal_zero_based=ordinal, source_sha256=None)
    row = pair.execute(meta, case, [str(pathlib.Path('target/debug/modsec-unit-replay').resolve())], [str(out / 'native')])
    rows.append(row)
(out / 'kat-results.json').write_text(json.dumps(rows, indent=2) + '\n')
assert all(r['compatible'] and all(r[s]['boolean_assertion'] == 'pass' and r[s]['capture_assertion'] != 'fail' for s in ('native', 'rust')) for r in rows)
PY
python3 - "$out" <<'PY'
import base64, json, pathlib, sys
sys.path.insert(0, 'verification/unit-replay')
import paired_operators as pair
out = pathlib.Path(sys.argv[1])
def frame(fields):
    return ('\t'.join(x.hex() for x in fields) + '\n').encode()
base = [b'fault-local', b'op', b'streq', b'pear', b'pear', b'0', b'pear']
requests = [b'bad\n', frame([*base, b'extra']), b'zz\t' + frame(base[1:]),
            frame([base[0], b'op', b'pmFromFile', b'../outside', *base[4:]]),
            frame([*base[:5], b'2', base[6]]), frame([*base[:6], b'plum'])]
rows = []
for request in requests:
    result = pair.invoke([str(out / 'native')], request)
    rows.append({'request_base64': base64.b64encode(request).decode(), 'result': result})
(out / 'native-fault-controls.json').write_text(json.dumps(rows, indent=2) + '\n')
assert all(x['result']['returncode'] == 2 and not base64.b64decode(x['result']['stdout_base64']) for x in rows)
PY
