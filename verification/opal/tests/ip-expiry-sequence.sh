#!/bin/sh
set -eu
: "${OPAL_ENGINE_SOURCE:?set OPAL_ENGINE_SOURCE to an authorized checkout}"
HERE=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
CANDIDATE=$(mktemp)
trap 'rm -f "$CANDIDATE" /tmp/opal-ip-expiry-reference' EXIT
"$HERE/build-candidate.sh" "$CANDIDATE"
g++ -std=c++17 -O2 -Wall -Wextra -Werror "$HERE/reference.cpp" -o /tmp/opal-ip-expiry-reference $(pkg-config --cflags --libs modsecurity) -lyajl -Wl,-rpath,/usr/local/lib
test "$(ldd /tmp/opal-ip-expiry-reference | awk '/libmodsecurity.so/{print $3}')" = /usr/local/lib/libmodsecurity.so.3
python3 - "$HERE/fixtures/ip-expiry-sequence.jsonl" "$CANDIDATE" /tmp/opal-ip-expiry-reference <<'PY'
import json, subprocess, sys
case = open(sys.argv[1], encoding='utf-8').read()
def observe(exe):
    p = subprocess.run([exe], input=case, text=True, capture_output=True, check=True)
    result = json.loads(p.stdout)
    assert result.get('accepted') is True, result
    tx = result['transactions']
    assert len(tx) == 6, result
    def messages(i): return [x.get('message', x) if isinstance(x, dict) else x for x in tx[i]['logs']]
    before = json.dumps(messages(2))
    after = json.dumps(messages(4))
    control = json.dumps(messages(5))
    assert 'expiry-value-present' in before, ('old value was not positively observed before expiry', result)
    assert 'expiry-value-absent' in after, ('absence was not positively observed after expiry', result)
    assert 'expiry-value-present' not in after, ('old value unexpectedly present after expiry', result)
    assert 'control-value-retained' in control, ('non-expiring control value was not retained', result)
observe(sys.argv[2]); observe(sys.argv[3])
print('expiry: lowercase views expires after wait; positive present/absent checks and retained control pass on both adapters')
PY
