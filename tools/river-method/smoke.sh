#!/bin/sh
# End-to-end paired smoke test; all traffic is local synthetic input.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../.." && pwd)
engine=${1:-${MODSEC_CRATE_DIR:-}}
if [ -z "$engine" ]; then echo 'usage: tools/river-method/smoke.sh MODSEC_CRATE_DIR' >&2; exit 2; fi
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
cxx=${CXX:-c++}
"$cxx" -std=c++17 -O2 $(pkg-config --cflags modsecurity) "$here/src/reference.cpp" \
  -o "$tmp/reference" $(pkg-config --libs modsecurity)
"$here/build-candidate.sh" "$engine" "$tmp/candidate"
cargo build --manifest-path "$here/Cargo.toml" --locked --release --target-dir "$tmp/river-target"
river="$tmp/river-target/release/river-method"
# Fixture deliberately contains a real LF in SecRule text and a literal TAB
# between lowercase hex fields. Method values are byte-encoded on the wire.
python3 - "$tmp/good.m1" "$tmp/reject.m1" <<'PY'
import sys
rule = b'SecRuleEngine On\nSecRule REQUEST_METHOD "@streq POST" "id:987654,phase:1,deny,status:403"'
wire = rule.hex().encode() + b'\t' + b'474554,504f5354,474554' + b'\n'
open(sys.argv[1], 'wb').write(wire)
bad = b'SecRuleEngine On\nSecRule REQUEST_METHOD "@streq POST" "id:987655,phase:1,deny,status:403' # missing quote
open(sys.argv[2], 'wb').write(bad.hex().encode() + b'\t474554\n')
PY
"$river" "$tmp/reference" "$tmp/candidate" "$tmp/good-evidence" < "$tmp/good.m1"
grep -q 'tx=0;.*intervention=0' "$tmp/good-evidence/reference.out"
grep -q 'tx=1;.*intervention=1' "$tmp/good-evidence/reference.out"
grep -q 'tx=2;.*intervention=0' "$tmp/good-evidence/reference.out"
grep -q 'tx=1;.*status=403' "$tmp/good-evidence/candidate.out"
"$river" "$tmp/reference" "$tmp/candidate" "$tmp/reject-evidence" < "$tmp/reject.m1"
grep -q 'accepted=0' "$tmp/reject-evidence/reference.out"
grep -q 'accepted=0' "$tmp/reject-evidence/candidate.out"
# A child adapter fault is an error, not a behavioral mismatch.
printf '#!/bin/sh\ncat >/dev/null\necho fault >&2\nexit 9\n' > "$tmp/fault"
chmod +x "$tmp/fault"
if "$river" "$tmp/fault" "$tmp/candidate" "$tmp/fault-evidence" < "$tmp/good.m1"; then
  echo 'adapter failure was incorrectly accepted' >&2; exit 1
fi
grep -q 'reference adapter fault' "$tmp/fault-evidence/fault.txt"
echo 'River method paired smoke passed: LF/TAB/hex, isolated transactions, rejection, adapter fault.'
