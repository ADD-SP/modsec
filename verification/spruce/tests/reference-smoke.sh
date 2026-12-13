#!/bin/sh
# Exercise emitted rules (not hand-written stand-ins) against the local v3.0.17 parser.
set -eu
command -v modsec-rules-check >/dev/null
cargo run --quiet --manifest-path verification/spruce/Cargo.toml -- --seed 7 --count 16 --family broad > /tmp/spruce-cases.tsv 2>/tmp/spruce-meta.json
python3 - <<'PY'
import binascii
for row in open('/tmp/spruce-cases.tsv', encoding='ascii'):
    fields = row.rstrip('\n').split('\t')
    assert fields[0] == 'v1'
    rule = binascii.unhexlify(fields[1]).decode('ascii')
    assert '\n+' not in rule and '\n+ ' not in rule
    assert int(fields[2]) >= 1
    # API accepts rule text as one argument; the fixture is entirely local.
    import subprocess
    subprocess.run(['/usr/local/bin/modsec-rules-check', rule], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
PY
