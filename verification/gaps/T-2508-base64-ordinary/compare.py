"""Compare only generated ordinary ASCII fruit conversions through public APIs."""
import base64
import json
import pathlib
import subprocess

root = pathlib.Path(__file__).resolve().parent
cases = [("empty", "", ""), ("empty-layout", "", "  \r\n \n ")]
for fruit in ("fig", "pear", "apple", "banana", "apricot", "mulberry"):
    encoded = base64.b64encode(fruit.encode("ascii")).decode("ascii")
    cases.append(("plain", fruit, encoded))
    for index in range(len(encoded) + 1):
        for layout in ("\n", "\r\n", " \n", "  \r\n"):
            cases.append((f"fold-{index}", fruit, encoded[:index] + layout + encoded[index:]))
    cases.append(("terminal-spaces", fruit, encoded + "  "))


def escaped(value):
    return value.replace("\r", "\\r").replace("\n", "\\n")


native = subprocess.run(
    ["/tmp/t2508-native"],
    input="".join(escaped(value) + "\n" for _, _, value in cases),
    text=True, capture_output=True, check=True,
)
rust = subprocess.run(
    ["target/debug/modsec-unit-replay"],
    input="".join("transform-base64Decode\t" + value.encode().hex() + "\n" for _, _, value in cases),
    text=True, capture_output=True, check=True,
)
(root / "native.stdout").write_text(native.stdout)
(root / "native.stderr").write_text(native.stderr)
(root / "rust.stdout").write_text(rust.stdout)
(root / "rust.stderr").write_text(rust.stderr)
ns, rs = native.stdout.splitlines(), rust.stdout.splitlines()
assert len(ns) == len(rs) == len(cases)
rows = []
for (label, fruit, value), n, r in zip(cases, ns, rs):
    n = n.split("\t")[1]
    rows.append(dict(label=label, fruit=fruit, input=value, native_hex=n,
                     rust_hex=r, agrees=n == r, expected_hex=fruit.encode().hex()))
(root / "comparisons.jsonl").write_text("".join(json.dumps(row) + "\n" for row in rows))
assert all(row["native_hex"] == row["expected_hex"] for row in rows)
assert all(row["agrees"] for row in rows)
print(f"{len(rows)} ordinary layout comparisons; zero differences; all decode to the generating fruit label")
