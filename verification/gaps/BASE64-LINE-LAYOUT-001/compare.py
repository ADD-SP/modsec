"""Offline ordinary fruit-label conversion only; no fixture or rule inputs."""
import base64
import json
import pathlib
import subprocess
import sys

root = pathlib.Path(__file__).resolve().parent
cases = [("empty", "", ""), ("spaces", "", "   "), ("line", "", " \n")]
for fruit in ["fig", "pear", "apple", "banana", "apricot", "mulberry"]:
    encoded = base64.b64encode(fruit.encode("ascii")).decode("ascii")
    variants = {
        "plain": encoded,
        "unpadded": encoded.rstrip("="),
        "lf": encoded[:4] + "\n" + encoded[4:],
        "crlf": encoded[:4] + "\r\n" + encoded[4:],
        "spaces_lf": encoded[:4] + "  \n" + encoded[4:],
        "spaces_crlf": encoded[:4] + "  \r\n" + encoded[4:],
        "end_spaces_lf": encoded + " \n",
        "end_spaces": encoded + "  ",
        "leading_space": " " + encoded,
        "interior_space": encoded[:2] + " " + encoded[2:],
        "tab": encoded + "\t",
        "bare_cr": encoded + "\r",
    }
    cases.extend((variant, fruit, value) for variant, value in variants.items())

def escaped(value):
    return value.replace("\r", "\\r").replace("\n", "\\n").replace("\t", "\\t")

native_input = "".join(escaped(value) + "\n" for _, _, value in cases)
native = subprocess.run(["/tmp/t2491-native"], input=native_input, text=True,
                        capture_output=True, check=True)
rust_input = "".join("transform-base64Decode\t" + value.encode().hex() + "\n"
                     for _, _, value in cases)
rust = subprocess.run(["target/debug/modsec-unit-replay"], input=rust_input,
                      text=True, capture_output=True, check=True)
(root / (sys.argv[1] + "-native.txt")).write_text(native.stdout)
(root / (sys.argv[1] + "-rust.txt")).write_text(rust.stdout)
(root / "native-version.txt").write_text(native.stderr)
native_rows = native.stdout.splitlines()
rust_rows = rust.stdout.splitlines()
assert len(native_rows) == len(rust_rows) == len(cases)
rows = []
for (variant, fruit, value), n, r in zip(cases, native_rows, rust_rows):
    n = n.split("\t")[1]
    rows.append(dict(variant=variant, fruit=fruit, input=value,
                     native_hex=n, rust_hex=r, agrees=n == r))
(root / (sys.argv[1] + ".jsonl")).write_text(
    "".join(json.dumps(row) + "\n" for row in rows))
print(f"{len(rows)} comparisons; {sum(not r['agrees'] for r in rows)} differences")
