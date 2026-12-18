#!/usr/bin/env bash
set -euo pipefail
# Repository root; only the tracked inert local fixtures are replayed.
dir=verification/ordinary-member-macros
out=${1:-/tmp/t2860-replay}
mkdir -p "$out"
g++ -std=c++17 "$dir/native.cpp" -o "$out/native" $(pkg-config --cflags --libs modsecurity)
cargo build -p modsec --locked --example ordinary_member_macros
for fixture in garden cookie-colon; do
    "$out/native" "$dir/$fixture.conf" > "$out/$fixture.native.out"
    target/debug/examples/ordinary_member_macros "$dir/$fixture.conf" > "$out/$fixture.rust.out"
done
if "$out/native" "$dir/invalid-assignment.conf" > "$out/invalid.native.out"; then
    echo 'invalid assignment unexpectedly accepted by reference' >&2
    exit 1
fi
if target/debug/examples/ordinary_member_macros "$dir/invalid-assignment.conf" > "$out/invalid.rust.out" 2> "$out/invalid.rust.stderr"; then
    echo 'invalid assignment unexpectedly accepted by Rust' >&2
    exit 1
fi
python3 - "$out" <<'PY'
from pathlib import Path
import sys
out = Path(sys.argv[1])
# Independent known answers, not read from either implementation's output.
queries = [("/garden?resource=peach", "peach"),
           ("/garden?resource=peach&resource=plum", "plum"),
           ("/garden?RESOURCE=plum&resource=peach", "peach"),
           ("/garden?resource=", ""), ("/garden", ""),
           ("/garden?resource=peach", "peach")]
cookies = [("orchard=peach; orchard=plum", "plum"),
           ("orchard=plum; ORCHARD=peach", "peach"),
           ("orchard=peach; orchard=", ""), ("orchard=", ""),
           ("other=plum", ""), ("", "")]
expected = ["load=1"]
for cookie, selected_cookie in cookies:
    for uri, selected_arg in queries:
        copy = f"{selected_arg}|{selected_arg}|fruit|{selected_cookie}"
        data = f"colon={selected_arg};dot={selected_arg};rule=;cookie={selected_cookie}"
        expected += [f"cookie={cookie}", f"uri={uri}", "method=GET headers=1",
                     f"copy={copy}", f"record=286001 msg=fruit data={data} severity=0",
                     f"record=286002 msg=later-read data={copy} severity=0"]
assert sum(line.startswith("uri=") for line in expected) == 36
for fixture in ["garden", "cookie-colon"]:
    native = (out / f"{fixture}.native.out").read_text().splitlines()
    assert native[0] == "ModSecurity v3.0.17 (Linux)"
    native = native[1:]
    rust = (out / f"{fixture}.rust.out").read_text().splitlines()
    assert native == expected, f"{fixture}: reference known-answer failure"
    assert rust == expected, f"{fixture}: Rust known-answer failure"
    # Fault controls: equal projections must stop comparing equal after either
    # a missing frame or a deliberately wrong selected value. Never erase them.
    assert native != rust[:-1]
    wrong = rust.copy()
    wrong[4] = "copy=WRONG"
    assert native != wrong
assert "load=0" in (out / "invalid.native.out").read_text()
assert "LoadError" in (out / "invalid.rust.stderr").read_text()
print("72 projected transactions match known answers; missing/wrong-value and invalid-load controls pass")
PY
