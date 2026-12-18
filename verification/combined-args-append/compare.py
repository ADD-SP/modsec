"""Compare disclosed public-API query fixtures without rewriting identities."""
from pathlib import Path
root = Path(__file__).resolve().parent
prefixes = ("LOAD|OK", "TX|", "CALL|", "KEEP|", "TXREAD|", "IDENTITY|")
def rows(path):
    return [line for line in path.read_text().splitlines() if line.startswith(prefixes)]
failures = []
for native in sorted((root / "after").glob("*.native.out")):
    if ".form." in native.name or "-2-" in native.name or native.name == "error.native.out":
        continue
    rust = native.with_name(native.name.replace(".native.", ".rust."))
    equal = rows(native) == rows(rust)
    print(native.name, "AGREE" if equal else "DIFFER")
    if not equal:
        failures.append(native.name)
# Rejection reason text is not required to be byte-identical.
for engine in ("native", "rust"):
    assert (root / f"after/error.{engine}.out").read_text().lstrip().startswith("LOAD|ERR|")
assert not failures, failures
