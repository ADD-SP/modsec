"""Compare disclosed fixtures; no identity rewriting or engine-dependent oracle."""
from pathlib import Path
import argparse

PREFIXES = ("LOAD|", "TX|", "CALL|", "KEEP|", "TXREAD|", "IDENTITY|")

def observations(text):
    # Metadata is printed at different points by the two public clients.
    return ([line for line in text.splitlines() if line.startswith(PREFIXES)],
            [line for line in text.splitlines() if line.startswith("META|")])

def equivalent(native, rust):
    return observations(native) == observations(rust)

def self_test():
    known = "LOAD|OK\nTX|0|/f\nCALL|1|m|ARGS:oak~silver\nKEEP|2|1|m|ARGS:oak~silver\nMETA|2|1|0|\nTXREAD|last|ARGS:oak\nIDENTITY|OWNED\n"
    assert equivalent(known, known)
    assert not equivalent(known, known.replace("ARGS:oak", "ARGS:/oak/"))
    assert not equivalent(known, known.replace("silver", "gold"))
    assert not equivalent(known, known.replace("META|2|1|0|", "META|2|1|1|"))
    assert not equivalent(known, known.replace("TXREAD|last|ARGS:oak\n", ""))

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("directory", nargs="?", type=Path, default=Path(__file__).parent / "after")
    args = parser.parse_args()
    self_test()
    for native_path in sorted(args.directory.glob("*.control.native.out")):
        rust_path = native_path.with_name(native_path.name.replace(".native.", ".rust."))
        assert native_path.read_text().lstrip().startswith("LOAD|ERR|"), native_path
        assert rust_path.read_text().lstrip().startswith("LOAD|ERR|"), rust_path
    paths = sorted(path for path in args.directory.glob("*.native.out") if ".control." not in path.name)
    assert len(paths) == 36, f"expected 36 fixture files, found {len(paths)}"
    total = 0
    for native_path in paths:
        rust_path = native_path.with_name(native_path.name.replace(".native.", ".rust."))
        native, rust = native_path.read_text(), rust_path.read_text()
        assert native.startswith("LOAD|OK\n") and rust.startswith("LOAD|OK\n"), native_path
        assert equivalent(native, rust), native_path
        count = sum(line.startswith("TX|") for line in native.splitlines())
        assert count == 15, (native_path, count)
        assert native.count("P1RET|1\n") == count and native.count("P2RET|1\n") == count
        assert native.count("INTERVENTION|0|0|0\n") == count
        assert rust.count("P1|Ok(Continue)\n") == count and rust.count("P2|Ok(Continue)\n") == count
        total += count
    print(f"AGREE: {len(paths)} fixture files, {total} paired transactions; known-answer and negative controls pass")
