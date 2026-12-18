"""Finite receipt assertions; reuses the earlier record/index known-answer checks."""
import pathlib
import runpy
import sys
from run import CASES

arguments = sys.argv[:]
sys.argv = [sys.argv[0]]
helpers = runpy.run_path(str(pathlib.Path(__file__).resolve().parents[1] / "audit-index-init/check.py"))
sys.argv = arguments
root = pathlib.Path(sys.argv[1])
for name, (primary, secondary, storage, directories, files) in CASES.items():
    healthy = name in ("primary", "both", "secondary-only", "storage-only")
    results = []
    for side in ("native", "rust"):
        receipt = (root / f"{name}-{side}.txt").read_text()
        assert receipt.startswith("EXIT 0\n"), receipt
        assert ("LOAD 0\n" if side == "native" else "LOAD accepted\n") in receipt
        assert receipt.count("headers=1 logging=1" if side == "native" else "headers=Ok(Continue) logging=Ok(Continue)") == 2
        if side == "rust" and name == "file-storage":
            assert receipt.count("RUNTIME DIAGNOSTIC") == 2
            assert "\nDIAGNOSTIC " not in receipt
        snapshot = root / f"{name}-{side}-tree"
        if not healthy:
            results.append(helpers["tree"](snapshot))
        else:
            records = list((snapshot / storage).rglob("*-apple")) + list((snapshot / storage).rglob("*-pear"))
            assert len(records) == 2
            facts = {p.name.rsplit("-", 1)[1]: helpers["normalize"](p.read_bytes()) for p in records}
            selected = secondary or primary
            if selected:
                rows = (snapshot / selected).read_text().splitlines()
                assert len(rows) == 2
                for row in rows:
                    path = row.rsplit(" ", 4)[1]
                    record = next(p for p in records if p.name == pathlib.Path(path).name)
                    helpers["validate"](row, record.read_bytes())
            if primary and secondary:
                assert (snapshot / primary).read_bytes() == b""
            results.append(facts)
    assert results[0] == results[1], name
    print("PASS", name)
