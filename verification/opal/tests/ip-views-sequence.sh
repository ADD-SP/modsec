#!/bin/sh
set -eu
: "${OPAL_ENGINE_SOURCE:?set OPAL_ENGINE_SOURCE to an authorized checkout}"
HERE=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
CANDIDATE=$(mktemp)
trap 'rm -f "$CANDIDATE"' EXIT
"$HERE/build-candidate.sh" "$CANDIDATE"
g++ -std=c++17 -O2 -Wall -Wextra -Werror "$HERE/reference.cpp" -o /tmp/opal-ip-views-reference $(pkg-config --cflags --libs modsecurity) -lyajl -Wl,-rpath,/usr/local/lib
test "$(ldd /tmp/opal-ip-views-reference | awk '/libmodsecurity.so/{print $3}')" = /usr/local/lib/libmodsecurity.so.3
python3 - "$HERE/fixtures/ip-views-sequence.jsonl" "$CANDIDATE" /tmp/opal-ip-views-reference <<'PY'
import json, subprocess, sys
case = open(sys.argv[1], encoding='utf-8').read()
def observe(exe):
    p = subprocess.run([exe], input=case, text=True, capture_output=True, check=True)
    result = json.loads(p.stdout)
    assert result['accepted'] is True, result
    assert len(result['transactions']) == 5, result
    tx = result['transactions']
    def saw(i): return 'ip-views-two' in json.dumps(tx[i].get('logs', []))
    assert not saw(0) and not saw(1) and saw(2) and not saw(4), tx
observe(sys.argv[2]); observe(sys.argv[3])
print('create/update/later read/delete/post-delete assertions passed on both adapters')
PY
