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
python3 - <<'PYENV'
import json, os
allow = ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTUP_TOOLCHAIN',
         'CARGO_BUILD_TARGET', 'LANG', 'LC_ALL', 'LC_CTYPE')
print(json.dumps({key: os.environ[key] for key in allow if key in os.environ}, sort_keys=True))
PYENV
sha256sum /opt/modsecurity-v3.0.17.tar.gz Cargo.lock \
  /usr/local/lib/libmodsecurity.so.3 \
  /opt/modsecurity-3.0.17/test/unit/unit{,_test}.cc \
  /opt/modsecurity-3.0.17/src/actions/transformations/transformation.cc \
  verification/unit-inventory/{reference_runner.cpp,run_reference.py,sources.json,cases.jsonl} \
  verification/unit-replay/{src/main.rs,src/factory_binding.rs,transformation_execution.py,test_transformation_execution.py}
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
         ('length','','0'), ('lowercase','',''),
         ('trimLeft','\tPear \n','Pear \n'), ('hexDecode','50656172','Pear'),
         ('compressWhitespace','Pear\t Apple','Pear Apple'),
         ('phpArgsNames','Pear.Apple','Pear.Apple'),
         ('unknown','Pear','Pear'), ('lowercase',r'P\x00E\x80R',r'p\x00e\x80r')]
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

python3 - "$out" <<'PY'
import hashlib, json, pathlib, tarfile, sys
root = pathlib.Path('/opt/modsecurity-3.0.17')
records = []
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as archive:
    for member in archive.getmembers():
        parts = pathlib.PurePosixPath(member.name).parts[1:]
        if not member.isfile() or not parts or parts[0] not in ('src', 'test', 'headers'):
            continue
        local = root.joinpath(*parts)
        raw = archive.extractfile(member).read()
        if local.read_bytes() != raw:
            raise ValueError(f'pristine tree mismatch: {local}')
        records.append({'path': '/'.join(parts), 'sha256': hashlib.sha256(raw).hexdigest()})
pathlib.Path(sys.argv[1], 'pristine-files.json').write_text(json.dumps(records, indent=2)+'\n')
print('pristine archive files compared:', len(records))
PY
# Actual malformed transport requests: preserve diagnostics, never compatibility.
python3 - "$out" <<'PY'
import base64, json, pathlib, sys
sys.path.insert(0, 'verification/unit-replay')
import transformation_execution as replay
rows = []
for side, command, requests in (
    ('rust', [str(pathlib.Path('target/debug/modsec-unit-replay').resolve())],
     [b'factory-transform-hexDecode\tzz\n', b'factory-transform-lowercase\t00\textra\n']),
    ('native', ['/tmp/modsec-reference-runner'], [b'malformed\n', b'zz\t00\t00\t00\t00\t00\t00\n'])):
    for request in requests:
        result = replay.invoke(command, request)
        rows.append(dict(side=side, request_base64=base64.b64encode(request).decode(), result=result))
        try:
            replay.parse_result(result, side == 'native', 'diagnostic', '00')
        except (ValueError, UnicodeError):
            pass
        else:
            raise AssertionError('malformed transport became an observation')
pathlib.Path(sys.argv[1], 'diagnostic-results.json').write_text(json.dumps(rows, indent=2)+'\n')
PY
