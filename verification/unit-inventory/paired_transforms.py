"""Paired synthetic-only transformation report; does not read any inventory."""
import hashlib
import base64
import json
import subprocess
import tempfile
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "unit-replay"))
from test_native_transform_kat import runner
from replay_transformations import replay_bound_entry, run_adapter, parse_adapter_output as runner_parse

ROOT = Path(__file__).resolve().parents[2]
CASES = (("lowercase", b"ApPlE", b"apple"), ("none", b"PeAr", b"PeAr"),
         ("lowercase", b"", b""), ("trim", b"  kiwi  ", b"kiwi"),
         ("length", b"plum", b"4"),
         ("trimLeft", b"  pear  ", b"pear  "),
         ("trimRight", b"  pear  ", b"  pear"),
         ("trimLeft", b" pear", b"pear"),
         ("trimRight", b"pear ", b"pear"),
         ("trimLeft", b"", b""), ("trimRight", b"", b""),
         ("trimLeft", b"pear", b"pear"), ("trimRight", b"pear", b"pear"),
         ("lowercase", b"ApPlE", b"apple"))


def paired_report(native_invoke=None, rust_invoke=run_adapter, expected=None):
    """Measure fixed inputs from each producer and compare only successful observations."""
    if native_invoke is None:
        runner.build_runner()
        native_invoke = lambda lines: subprocess.run(
            [str(runner.BINARY)], input="".join(lines).encode("ascii"),
            capture_output=True, check=True).stdout
    expected = list(expected) if expected is not None else [x[2] for x in CASES]
    rows = []
    with tempfile.TemporaryDirectory(dir=ROOT) as tmp:
        fixture = Path(tmp) / "immutable-fruit.input"
        # The immutable source is the declared case list, not a detached marker.
        source_bytes = json.dumps([
            ({"type": "tfn", "name": name, "input": value.decode("ascii")} |
             ({"output": wanted.decode("ascii")} if wanted is not None else {}))
            for (name, value, _), wanted in zip(CASES, expected)
        ], sort_keys=True, separators=(",", ":")).encode("ascii") + b"\n"
        fixture.write_bytes(source_bytes)
        digest = hashlib.sha256(source_bytes).hexdigest()
        if fixture.read_bytes() != source_bytes:
            raise ValueError("synthetic source changed before measurement")
        source_path = fixture.relative_to(ROOT).as_posix()
        # Create and verify the immutable source before invoking either producer.
        native_cases = [{"type": "tfn", "name": n, "input": v.decode("ascii")} |
                        ({"output": e.decode("ascii")} if e is not None else {})
                        for (n, v, _), e in zip(CASES, expected)]
        # Authenticate the native batch against the captured bytes before it
        # runs; legacy three-field groups carry no producer-side provenance.
        native_rows = runner.replay_cases([("synthetic-fruit", native_cases, "transformations",
                                            digest, list(range(len(native_cases))), source_bytes)], native_invoke)
        for i, ((name, value, _), wanted) in enumerate(zip(CASES, expected)):
            declared_case = {"type": "tfn", "name": name, "input": value.decode("ascii")} | (
                {"output": wanted.decode("ascii")} if wanted is not None else {})
            # Bind the actual Rust producer observation to these exact trusted
            # in-memory source bytes and occurrence before invoking it.
            rust = replay_bound_entry(source_bytes, "synthetic-fruit", i,
                                      declared_case, rust_invoke)
            native = native_rows[i] if i < len(native_rows) else {}
            # Neither producer may borrow another case's output or survive a
            # changed source. Ordinal and producer-specific input are checked.
            source_current = fixture.read_bytes() == source_bytes and hashlib.sha256(fixture.read_bytes()).hexdigest() == digest
            native_valid = (source_current and native.get("source") == "synthetic-fruit"
                            and native.get("source_sha256") == digest
                            and native.get("identity", {}).get("source_sha256") == digest
                            and native.get("identity", {}).get("ordinal") == i
                            and native.get("category") == "transformations"
                            and native.get("ordinal") == i and native.get("case", {}).get("name") == name
                            and native.get("case", {}).get("input") == value.decode("ascii")
                            and native.get("effective_input_hex") == value.hex() and native.get("actual") is not None)
            raw_stdout = rust.get("adapter_stdout_base64")
            try:
                raw_stdout = base64.b64decode(raw_stdout, validate=True) if isinstance(raw_stdout, str) else None
            except (ValueError, TypeError):
                raw_stdout = None
            # The actual value must be decoded from the measured wire record;
            # a detached ledger hex field or assertion is not a measurement.
            wire_actual, wire_error = runner_parse(raw_stdout, rust.get("adapter_returncode"))
            rust_valid = (source_current and rust.get("source_sha256") == digest
                          and rust.get("source_case") == declared_case
                          and rust.get("ordinal") == i and rust.get("id") == f"transformations:synthetic-fruit#{i}"
                          and rust.get("category") == "transformations" and rust.get("input_hex") == value.hex()
                          and rust.get("actual_output_hex") is not None and rust.get("adapter_returncode") == 0 and wire_error is None
                          and wire_actual is not None and wire_actual.hex() == rust.get("actual_output_hex"))
            nactual = bytes.fromhex(native["actual"]) if native_valid else None
            ractual = bytes.fromhex(rust["actual_output_hex"]) if rust_valid else None
            ntransport = native.get("error")
            rtransport = rust.get("adapter_error")
            equal = nactual == ractual if nactual is not None and ractual is not None else None
            rows.append({"source": "synthetic-fruit", "ordinal": i, "input_sha256": hashlib.sha256(value).hexdigest(),
                         "input_hex": value.hex(), "source_sha256": digest,
                         "expectation": {"native": {"state": native.get("expectation_state", "unavailable"), "raw": native.get("expected")},
                                         "rust": {"state": rust.get("expected_output_state", "unavailable"), "raw": rust.get("expected_output_raw")}},
                         "native": {"actual_hex": nactual.hex() if nactual is not None else None,
                                    "raw_output": native.get("raw_observation"), "transport_error": ntransport},
                         "rust": {"actual_hex": ractual.hex() if ractual is not None else None,
                                  "raw_stdout_base64": rust.get("adapter_stdout_base64"),
                                  "raw_stderr_base64": rust.get("adapter_stderr_base64"), "transport_error": rtransport},
                         "actuals_equal": equal,
                         "producer_validity": {"native": native_valid, "rust": rust_valid,
                                               "source_digest": digest, "entry_ordinal": i},
                         "comparisons": {"native_expectation": native.get("comparison"),
                                         "rust_expectation": rust.get("actual_equals_expected"),
                                         "cross_engine": equal},
                         "availability": "available" if equal is not None else "unavailable"})
    return {"scope": "fixed synthetic lowercase/none/trim/trimLeft/trimRight/length fruit transformations only", "rows": rows}


def write_report(path, **kwargs):
    Path(path).write_text(json.dumps(paired_report(**kwargs), sort_keys=True, indent=2) + "\n")
