"""Check finite retained pairs without hiding the unchanged control differences."""
from pathlib import Path

ROOT = Path(__file__).parent

def records(name):
    txs = []
    for line in (ROOT / name).read_text().splitlines():
        if line.startswith("TX "):
            txs.append((line[3:], []))
        else:
            txs[-1][1].append(line)
    return txs

native, before, after = (records(f) for f in ["native.out", "before.out", "after.out"])
assert len(native) == len(before) == len(after) == 10
repaired, residual = 0, 0
for (uri, expected), (old_uri, old), (new_uri, new) in zip(native, before, after):
    assert uri == old_uri == new_uri
    assert len(expected) == len(old) == len(new)
    for actual, prior, wanted in zip(new, old, expected):
        # Precisely the intended baseline-to-fix delta: add the source family
        # to every physical name carried through same-rule and later TX data.
        qualified = prior.replace("Dill:", "ARGS_GET:Dill:").replace("Basil:", "ARGS_GET:Basil:")
        qualified = qualified.replace("name=Dill;", "name=ARGS_GET:Dill;").replace("name=Basil;", "name=ARGS_GET:Basil;")
        assert actual == qualified, (uri, actual, qualified)
        repaired += actual != prior
        if actual != wanted:
            assert uri in ["/garden?Dill=pear&Basil=lime&Dill=plum", "/garden?Basil=lime&Dill=plum&Dill=pear"]
            # No normalization of the retained raw observations; the sole
            # outstanding field in these records is existing final capture.
            strip_capture = lambda s: ";".join(x for x in s.split(";") if not x.startswith("capture="))
            assert strip_capture(actual) == strip_capture(wanted)
            residual += 1
assert repaired == 14 and residual == 4
for kind in ["bare", "lower", "literal"]:
    assert records(f"{kind}.native.out") == records(f"{kind}.rust.out")
pattern_native, pattern_rust = records("pattern.native.out"), records("pattern.rust.out")
assert len(pattern_native) == len(pattern_rust) == 4
for (uri, native_lines), (rust_uri, rust_lines) in zip(pattern_native, pattern_rust):
    assert uri == rust_uri
    assert [line.replace("ARGS_GET:/^Dill$/", "ARGS_GET:Dill") for line in rust_lines] == native_lines
print("10 bare RX pairs: 14 repaired message records; 4 unchanged capture-field residuals in 2 transactions")
print("12 string control pairs (bare/lowercase/literal): exact agreement")
print("4 pattern controls: existing identity residual in 2 transactions retained, not fixed")
assert records("order.native.out") == records("order.rust.out")
assert len(records("order.native.out")) == 7
print("7 retained order-regression pairs: exact agreement, including both single-key distinct-value orders")
