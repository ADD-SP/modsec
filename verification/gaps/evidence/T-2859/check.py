"""Targeted synthetic known answers, not a general REG adapter."""
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def check(native, rust):
    def observations(text, side):
        rows = [line.split("\t") for line in text.splitlines()]
        loads = {r[1]: r[2] for r in rows if r[0] == "LOAD"}
        assert len(loads) == 7 and set(loads.values()) == {"OK"}
        returns = [r for r in rows if r[0] == "RETURN"]
        assert len(returns) == 126
        assert all(r[4] == ("1" if side == "native" else "Ok(Continue)") for r in returns)
        messages = {(r[1], r[2], r[3], r[4]): r[6] for r in rows if r[0] == "MSG"}
        assert len(messages) == 105
        for case in loads:
            for transaction in ("1", "2", "3"):
                n = "4" if transaction == "3" else "2"
                if case.endswith("-chain"):
                    expected, rule = f"pear|{n}", "880121"
                elif case.endswith("-delete"):
                    expected, rule = "color=;number=;shape=;flag=", "880110"
                elif case == "global-one":
                    expected, rule = "color=;number=;shape=;flag=1", "880110"
                else:
                    expected, rule = f"color=pear;number={n};shape=round;flag=", "880110"
                for phase in ("1", "2", "3", "4", "5"):
                    assert messages[(case, transaction, phase, rule)] == expected
        return messages
    assert observations(native, "native") == observations(rust, "rust")


if __name__ == "__main__":
    native = (ROOT / "raw/native.tsv").read_text()
    rust = (ROOT / "raw/rust-after.tsv").read_text()
    check(native, rust)
    # Fault controls: wrong readback, missing execution and false load result
    # must each fail, even if a superficial exit-code comparison would pass.
    for bad in (rust.replace("color=pear", "color=plum", 1),
                "\n".join(rust.splitlines()[1:]),
                rust.replace("LOAD\tsession\tOK", "LOAD\tsession\tERR", 1)):
        try:
            check(native, bad)
        except (AssertionError, KeyError):
            continue
        raise AssertionError("fault control was not detected")
    print("7 cases, 21 ordered transactions, 105 stage readbacks; 3 fault controls passed")
