#!/usr/bin/env python3
from pathlib import Path

root = Path(__file__).resolve().parent
labels = ("quince-8!#2", "pomelo.note_6!", "rambutan", "guava,durian")
controls = (
    "SecRuleEngine On\n"
    'SecRule REQUEST_METHOD "@streq PATCH" "id:87501,phase:1,pass,log,msg:\'apple\',setvar:tx.fruit=pear"\n'
    'SecRule REQUEST_URI "@streq /orchard" "id:87502,phase:1,pass,log,msg:\'plum\'"\n'
    'SecRule TX:fruit "@streq pear" "id:87503,phase:1,pass,log,msg:\'readback\'"\n'
)
count = 0
for prefix in ("\n", "\r\n"):
    for ending in ("", "\n", "\r\n"):
        for label in labels:
            name = f"continued-{label}-p{len(prefix)}-e{len(ending)}.conf"
            expected = (
                controls + 'SecRule REQUEST_METHOD \\' + prefix
                + '  "@streq PATCH" "id:87421,phase:1,pass,log,msg:\'' + label + '"' + ending
            )
            actual = (root / "fixtures" / name).read_bytes()
            assert actual == expected.encode(), name
            count += 1
minimal = (
    "SecRuleEngine On\n"
    + "SecRule REQUEST_METHOD " + "\\" + "\n"
    + '  "@streq PATCH" "id:87421,phase:1,pass,log,msg:\'quince-8!#2"'
)
assert (root / "fixtures" / "public-minimal.conf").read_bytes() == minimal.encode()
print(f"shared_fixture_bytes={count} public_minimal=1 mismatches=0")
