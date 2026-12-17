"""Compare only labelled ordinary garden reference and singular-selection records."""
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parent
CASES = ROOT.parent / "multiple-lowercase" / "cases.tsv"


def native_records(path):
    records = {}
    case = None
    current = None
    for line in path.read_text().splitlines():
        if line.startswith("CASE="):
            case = line.removeprefix("CASE=")
        elif line.startswith("LOAD="):
            assert line == "LOAD=1 ERROR=", line
        elif line.startswith("TX="):
            ordinal, uri = line.removeprefix("TX=").split(" URI=", 1)
            current = {"uri": uri, "ref": None, "selected": None}
            key = (case, int(ordinal))
            assert key not in records
            records[key] = current
        elif line.startswith("REF="):
            assert current["ref"] is None
            current["ref"] = line.removeprefix("REF=")
        elif line.startswith("SELECTED="):
            assert current["selected"] is None
            current["selected"] = line.removeprefix("SELECTED=")
        elif line.startswith("RET="):
            assert line == "RET=1,1 INTERVENTION=0", line
            current["continued"] = True
    assert records and all(row.get("continued") for row in records.values())
    return records


def option(value):
    if value == "None":
        return None
    assert value.startswith('Some("') and value.endswith('")'), value
    return json.loads(value[5:-1])


def compare(rust_path):
    native = native_records(ROOT.parent / "multiple-lowercase" / "native-selection.out")
    variants = native_records(ROOT / "native-variant.out")
    assert not (native.keys() & variants.keys())
    native.update(variants)
    rust = {}
    pattern = r"CASE=(\w+) TX=(\d+) REF=(.*?) MESSAGES=(\d+) SELECTED=(.*)"
    for line in rust_path.read_text().splitlines():
        match = re.fullmatch(pattern, line)
        if match:
            label, ordinal, reference, count, selected = match.groups()
            key = (label, int(ordinal))
            assert key not in rust
            rust[key] = (option(reference), int(count), option(selected))
    expected_keys = set()
    for line in CASES.read_text().splitlines():
        label, _, _, uri, reference, selected, rust_selected = line.split("\t")
        assert selected == rust_selected, label
        expected = (None, 0, None) if reference == "-" else (reference, 1, selected)
        for ordinal in range(2):
            key = (label, ordinal)
            expected_keys.add(key)
            row = native[key]
            assert row["uri"] == uri, key
            assert (row["ref"], int(row["ref"] is not None), row["selected"]) == expected, key
            assert rust[key] == expected, (key, rust[key], expected)
    assert native.keys() == rust.keys() == expected_keys
    print(f"PASS: {len(expected_keys)} labelled transactions agree on references, message count, singular logdata and Continue; native loads accepted.")


if __name__ == "__main__":
    compare(Path(sys.argv[1]) if len(sys.argv) == 2 else ROOT / "after.out")
