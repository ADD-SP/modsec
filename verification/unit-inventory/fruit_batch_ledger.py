"""Fixed five-case synthetic byte-observation ledger; no inventory access."""
import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "unit-replay"))
import run_reference
import replay
import replay_transformations
import paired_report

# category, operation, byte input, argument, expected result
CASES = (
    ("operators", "contains", b"apple", b"app", True),
    ("operators", "contains", b"pear", b"zzz", False),
    ("transformations", "lowercase", b"ApPlE", b"", b"apple"),
    ("transformations", "none", b"PeAr", b"", b"PeAr"),
    ("transformations", "lowercase", b"", b"", b""),
)


def paired_report(native_invoke=None, rust_invoke=None, expected=None, omit_native=()):
    expected = list(expected) if expected is not None else [c[4] for c in CASES]
    if len(expected) != len(CASES):
        raise ValueError("expectation_count")
    if native_invoke is None:
        run_reference.build_runner()
        native_invoke = lambda lines: subprocess.run(
            [str(run_reference.BINARY)], input="".join(lines).encode("ascii"),
            capture_output=True, check=True).stdout
    if rust_invoke is None:
        rust_invoke = None
    native_specs = []
    for category, name, inp, arg, want in CASES:
        if category == "operators":
            native_specs.append({"type": "op", "name": name, "input": inp.decode(),
                                "param": arg.decode(), "ret": int(bool(want))})
        else:
            native_specs.append({"type": "tfn", "name": name, "input": inp.decode(),
                                "output": want.decode() if isinstance(want, bytes) else str(want)})
    native_raw_rows = run_reference.replay_cases(
        [("synthetic-fruit-mixed", native_specs[:2], "operators"),
         ("synthetic-fruit-mixed", native_specs[2:], "transformations")], native_invoke)
    # A single immutable admitted root is byte-attested. It is provenance only;
    # actual input byte digests are independently recorded on every row.
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        source = root / "fruit-cases.json"
        source.write_bytes(json.dumps({"manifest": "fixed-fruit-batch-v1",
                                      "case_count": len(CASES)}, sort_keys=True).encode())
        root_digest = hashlib.sha256(source.read_bytes()).hexdigest()
        rows = []
        for i, (category, name, inp, arg, _) in enumerate(CASES):
            want = expected[i]
            if category == "operators":
                item = {"name": name, "input": inp.decode(), "param": arg.decode(),
                        "ret": int(bool(want))}
                if rust_invoke is None:
                    proc = subprocess.run(["cargo", "run", "--manifest-path",
                        str(HERE.parents[1] / "unit-replay" / "Cargo.toml"), "--locked", "--quiet"],
                        input=f"contains\t{inp.hex()}\t{arg.hex()}\n".encode(), capture_output=True,
                        cwd=HERE.parents[1])
                    raw = proc.stdout
                    actual = raw == b"observed\t1\n" if proc.returncode == 0 and raw in (b"observed\t0\n", b"observed\t1\n") else None
                    rust = {"observation": actual, "assertion": "pass" if actual == bool(want) else "fail",
                            "raw_stdout_base64": __import__('base64').b64encode(raw).decode(),
                            "adapter_error": None if actual is not None else f"exit={proc.returncode}; stderr={proc.stderr.hex()}"}
                else:
                    rust = replay.replay_entry({"source": "synthetic-fruit-mixed", "ordinal": i,
                                               "case": item}, rust_invoke)
                native = native_raw_rows[i]
                na = native.get("actual")
                ra = rust.get("observation")
                n_assert = native.get("comparison")
                r_assert = rust.get("assertion")
                raw_n, raw_r = native.get("raw_observation"), rust.get("raw_stdout_base64")
                native_err, rust_err = native.get("error"), rust.get("adapter_error")
            else:
                j = i - 2
                item = {"name": name, "input": inp.decode(),
                        "output": want.decode() if isinstance(want, bytes) else str(want)}
                tr = replay_transformations.replay_entry(
                    {"source": "synthetic-fruit-mixed", "ordinal": i, "case": item},
                    replay_transformations.run_adapter if rust_invoke is None else
                    (lambda req: rust_invoke(req)))
                native = native_raw_rows[i]
                na = native.get("actual")
                ra = tr.get("actual_output_hex")
                n_assert = native.get("comparison")
                r_assert = tr.get("actual_equals_expected")
                raw_n, raw_r = native.get("raw_observation"), tr.get("adapter_stdout_base64")
                native_err, rust_err = native.get("error"), tr.get("adapter_error")
            if i in omit_native:
                na, n_assert, native_err = None, None, "observation_missing_control"
            nbytes = (bytes.fromhex(na) if category == "transformations" and na is not None else
                      (na if category == "operators" else None))
            rbytes = (bytes.fromhex(ra) if category == "transformations" and ra is not None else ra)
            reliable = nbytes is not None and rbytes is not None and not native_err and not rust_err
            rows.append({
                "position": i, "category": category, "operation": name,
                "input_hex": inp.hex(), "input_sha256": hashlib.sha256(inp).hexdigest(),
                "admitted_root": {"sha256": root_digest, "immutable": True},
                "native_raw": raw_n, "rust_raw": raw_r,
                "native_actual": na, "rust_actual": ra,
                "native_assertion": n_assert, "rust_assertion": r_assert,
                "actuals_equal": (nbytes == rbytes) if reliable else None,
                "availability": "available" if reliable else "unavailable",
                "errors": {"native": native_err, "rust": rust_err},
            })
        return {"scope": "five explicit synthetic fruit cases; no inventory",
                "rows": rows}
