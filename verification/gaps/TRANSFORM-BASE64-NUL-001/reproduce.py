#!/usr/bin/env python3
"""Offline self-comparison, not an independent verification or random campaign."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile

ROOT = Path(__file__).resolve().parents[3]
BASE = ROOT / 'verification/gaps/BASE64-NUL-PREFIX-001'
OUT = Path(sys.argv[1]).resolve()
OUT.mkdir(parents=True, exist_ok=True)
os.chdir(ROOT)

# Authenticate pristine Appendix A sources, not a diagnostic/instrumented build.
archive = Path('/opt/modsecurity-v3.0.17.tar.gz')
assert hashlib.sha256(archive.read_bytes()).hexdigest() == 'f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50'
records = []
with tarfile.open(archive) as tar:
    for entry in tar.getmembers():
        parts = Path(entry.name).parts[1:]
        if not entry.isfile() or not parts or parts[0] not in ('src', 'test', 'headers'):
            continue
        raw = tar.extractfile(entry).read()
        assert Path('/opt/modsecurity-3.0.17', *parts).read_bytes() == raw, entry.name
        records.append({'path': '/'.join(parts), 'sha256': hashlib.sha256(raw).hexdigest()})
(OUT / 'pristine-files.json').write_text(json.dumps(records, indent=2) + '\n')
(OUT / 'inherited-env.json').write_text(json.dumps({k: v for k, v in os.environ.items()
    if k.startswith(('CARGO_', 'RUST'))}, indent=2) + '\n')
with (OUT / 'native-build.txt').open('w') as stream:
    for command in (['pkg-config', '--cflags', '--libs', 'modsecurity'],
                    ['c++', '--version'],
                    ['sha256sum', '/usr/local/lib/libmodsecurity.so.3'],
                    ['cat', '/opt/modsecurity-3.0.17/src/config.h']):
        subprocess.run(command, stdout=stream, check=True)
subprocess.run(['bash', str(BASE / 'reproduce.sh'), str(OUT)], check=True)
with (OUT / 'linkage.txt').open('w') as stream:
    subprocess.run(['ldd', str(OUT / 'native')], stdout=stream, check=True)

# Ordinary private hex fixtures: every original-input NUL insertion boundary,
# then every possible single byte after valid and invalid terminated prefixes.
encoded = b'VGVzdENhc2U='
cases = []
for offset in range(len(encoded) + 1):
    value = encoded[:offset] + b'\0' + encoded[offset:]
    expected = {0: b'', 4: b'Tes', 8: b'TestCa', 12: b'TestCase'}.get(offset, value)
    cases.append((f'offset-{offset}', value, expected))
for suffix in range(256):
    cases.append((f'valid-suffix-{suffix}', b'AA==\0' + bytes([suffix]), b'\0'))
    value = b'!\0' + bytes([suffix])
    cases.append((f'invalid-suffix-{suffix}', value, value))
raw = ''.join(f'{name}\t{value.hex()}\n' for name, value, _ in cases).encode()
(OUT / 'boundary-inputs.tsv').write_bytes(raw)
(OUT / 'boundary-expected.json').write_text(json.dumps([
    {'id': name, 'output_hex': expected.hex()} for name, _, expected in cases], indent=2) + '\n')
outputs = []
for side, command in [('native', [str(OUT / 'native')]),
                      ('rust', ['cargo', 'run', '-p', 'modsec', '--example', 'base64_nul_probe', '--locked'])]:
    result = subprocess.run(command, input=raw, capture_output=True, check=True)
    (OUT / f'boundary-{side}.tsv').write_bytes(result.stdout)
    (OUT / f'boundary-{side}.stderr').write_bytes(result.stderr)
    outputs.append([line.split('\t') for line in result.stdout.decode().splitlines()])
assert len(outputs[0]) == len(outputs[1]) == len(cases) == 525
for (name, value, expected), n, r in zip(cases, *outputs):
    assert len(n) == 8 and len(r) == 7
    assert n[:5] == r[:5] == [name, str(len(value)), value.hex(), str(len(expected)), expected.hex()]
    # None of these component outputs is apple: both chain methods continue.
    assert r[5:] == ['GET:Continue', 'POST:Continue']
    for observed in n[6:]:
        assert observed.split(':')[1:5] == ['1', '1', '1', '0']
summary = {'boundary_pairs': 525, 'boundary_transaction_pairs': 1050,
           'existing_pairs': 20, 'existing_transaction_pairs': 40,
           'pristine_files_compared': len(records),
           'scope': 'author self-test; deterministic ordinary fixtures; no independence or random-count claim'}
(OUT / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
print(json.dumps(summary))
