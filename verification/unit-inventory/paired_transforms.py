"""Paired synthetic-only transformation report; does not read any inventory."""
import hashlib
import json
import subprocess
import tempfile
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "unit-replay"))
from test_native_transform_kat import runner
from replay_transformations import replay_entry, run_adapter

ROOT = Path(__file__).resolve().parents[2]
CASES = (("lowercase", b"ApPlE", b"apple"), ("none", b"PeAr", b"PeAr"),
         ("lowercase", b"", b""))


def paired_report(native_invoke=None, rust_invoke=run_adapter, expected=None):
    """Measure fixed inputs from each producer and compare only successful observations."""
    if native_invoke is None:
        runner.build_runner()
        native_invoke = lambda lines: subprocess.run(
            [str(runner.BINARY)], input="".join(lines).encode("ascii"),
            capture_output=True, check=True).stdout
    expected = list(expected) if expected is not None else [x[2] for x in CASES]
    native_cases = [{"type": "tfn", "name": n, "input": v.decode("ascii"),
                     "output": e.decode("ascii")} for (n, v, _), e in zip(CASES, expected)]
    native_rows = runner.replay_cases([("synthetic-fruit", native_cases, "transformations")], native_invoke)
    rows = []
    with tempfile.TemporaryDirectory(dir=ROOT) as tmp:
        fixture = Path(tmp) / "immutable-fruit.input"
        fixture.write_bytes(b"synthetic immutable fruit transform batch v1\n")
        digest = hashlib.sha256(fixture.read_bytes()).hexdigest()
        for i, ((name, value, _), wanted) in enumerate(zip(CASES, expected)):
            base = {"source": "synthetic-fruit", "source_path": fixture.relative_to(ROOT).as_posix(),
                    "ordinal": i, "case": {"name": name, "input": value.decode("ascii"),
                                             "output": wanted.decode("ascii")}}
            rust = replay_entry(base, rust_invoke)
            native = native_rows[i]
            nactual = bytes.fromhex(native["actual"]) if native.get("actual") is not None else None
            ractual = bytes.fromhex(rust["actual_output_hex"]) if rust.get("actual_output_hex") is not None else None
            ntransport = native.get("error")
            rtransport = rust.get("adapter_error")
            equal = nactual == ractual if nactual is not None and ractual is not None else None
            rows.append({"source": "synthetic-fruit", "ordinal": i, "input_sha256": hashlib.sha256(value).hexdigest(),
                         "input_hex": value.hex(), "source_sha256": digest,
                         "expectation": {"native": {"state": native["expectation_state"], "raw": native.get("expected")},
                                         "rust": {"state": rust["expected_output_state"], "raw": rust["expected_output_raw"]}},
                         "native": {"actual_hex": nactual.hex() if nactual is not None else None,
                                    "raw_output": native.get("raw_observation"), "transport_error": ntransport},
                         "rust": {"actual_hex": ractual.hex() if ractual is not None else None,
                                  "raw_stdout_base64": rust["adapter_stdout_base64"],
                                  "raw_stderr_base64": rust["adapter_stderr_base64"], "transport_error": rtransport},
                         "actuals_equal": equal,
                         "comparisons": {"native_expectation": native.get("comparison"),
                                         "rust_expectation": rust.get("actual_equals_expected"),
                                         "cross_engine": equal},
                         "availability": "available" if equal is not None else "unavailable"})
    return {"scope": "fixed synthetic lowercase/none fruit transformations only", "rows": rows}


def write_report(path, **kwargs):
    Path(path).write_text(json.dumps(paired_report(**kwargs), sort_keys=True, indent=2) + "\n")
