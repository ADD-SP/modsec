import re
from pathlib import Path
s = Path("outcomes.txt").read_text()
cases = {}
for chunk in s.split("CASE ")[1:]:
    cases[chunk.split()[0]] = chunk
assert len(cases) == 6
expected = {
"post-mixed": ('3 "apple" "plum" "pear"', '2 "apple" "plum"', '1 ""', 'apple','apple'),
"get-mixed": ('3 "apple" "plum" "pear"', '2 "apple" "plum"', '1 ""', 'apple','apple'),
"post-body": ('2 "apple" "plum"', '2 "apple" "plum"', '1 ""', 'apple','apple'),
"post-empty": ('1 "pear"', '0', '0', 'pear',''),
"get-query-repeat": ('2 "plum" "pear"', '0', '0', 'plum',''),
"fresh-empty": ('0', '0', '0', '',''),
}
for label, (args, post, empty, a, p) in expected.items():
    c = cases[label]
    for phase in range(2,6):
        assert f"READ {phase} ARGS:fruit count={args}\n" in c
        assert f"READ {phase} ARGS_POST:fruit count={post}\n" in c
        assert f"READ {phase} ARGS_POST:empty count={empty}\n" in c
        assert f"READ {phase} ARGS_POST:missing count=0\n" in c
        assert re.search(rf'MESSAGE phase={phase} .*msg="fruit-macro" data="A={a};P={p};E=;H=', c)
        assert ('msg="present-empty"' in c) == (label in {"post-mixed","get-mixed","post-body"})
        for fruit in ("plum","apple"):
            hit = f'MESSAGE phase={phase} id={183500+phase*100+(5 if fruit=="plum" else 6)} msg="ARGS_POST-{fruit}"'
            assert (hit in c) == (label in {"post-mixed","get-mixed","post-body"})
    assert not re.search(r'RET .*=(?!1\b)\d', c)
assert all('count=0' in line for line in cases["fresh-empty"].splitlines() if line.startswith("READ "))
print("PASS: six sequential fresh transactions; phase2–5 readbacks/macros/rule hits, present-empty vs absent, returns=1.")
