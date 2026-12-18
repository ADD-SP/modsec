"""Bounded diagnostic checker: byte/length pairs, chain outcomes, KAT/negative controls."""
import copy
import sys
from pathlib import Path


def check(native, rust):
    assert len(native) == len(rust) == 20
    for n, r in zip(native, rust):
        assert len(n) == 8 and len(r) == 7, (n, r)
        assert n[:5] == r[:5], (n, r)
        assert int(n[1]) == len(bytes.fromhex(n[2]))
        assert int(n[3]) == len(bytes.fromhex(n[4]))
        for ni, ri in zip(n[6:], r[5:]):
            fields = ni.split(":")
            assert fields[1:4] == ["1", "1", "1"], n
            denied = fields[4] == "1"
            assert denied == ("Deny" in ri), (n, r)
            if denied:
                assert fields[5] == "409" and "status: 409, rule_id: 27901" in ri, (n, r)
    rows = {r[0]: r for r in rust}
    assert rows["official-5"][3:5] == ["8", "5465737443617365"]
    assert rows["nul-first"][3:5] == ["0", ""]
    assert rows["decoded-nul"][3:5] == ["2", "00ff"]
    assert rows["nul-suffix"][3:5] == ["5", "6170706c65"]
    assert "Deny" in rows["nul-suffix"][5] and rows["nul-suffix"][6] == "POST:Continue"
    for name in ["unpadded-prefix", "invalid-prefix", "inside-quantum", "soh-control", "high-control", "tab-control"]:
        assert rows[name][1:3] == rows[name][3:5], name
        assert rows[name][5:] == ["GET:Continue", "POST:Continue"]


if __name__ == "__main__":
    path = Path(sys.argv[1])
    native = [s.split("\t") for s in (path / "native.tsv").read_text().splitlines()]
    rust = [s.split("\t") for s in (path / "rust.tsv").read_text().splitlines()]
    check(native, rust)
    for field, value in [(4, "00"), (5, "GET:Deny { status: 409, rule_id: 27901 }")]:
        bad = copy.deepcopy(rust)
        bad[0][field] = value
        try:
            check(native, bad)
        except AssertionError:
            pass
        else:
            raise AssertionError("negative control was not rejected")
    print("20 component byte/length pairs and 40 transaction chain outcomes agree; known-answer and two corrupted-result negative controls pass")
