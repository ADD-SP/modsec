#!/usr/bin/env python3
"""Replay unchanged transformation inventory through the public byte API."""
import json
import re
import base64
import hashlib
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

def upstream_json2bin(value):
    """Match upstream unit_test.cc json2bin after JSON string decoding."""
    def replace(match, width):
        digits = re.match(r"[0-9a-fA-F]+", match.group(1))
        if digits is None:
            return match.group(0)
        byte = int(digits.group(0)[:width], 16) & 0xff
        return chr(byte if byte < 0x80 else 0xdc00 + byte)
    value = re.sub(r"\\x([a-z0-9A-Z]{2})", lambda m: replace(m, 2), value)
    return re.sub(r"\\u([a-z0-9A-Z]{4})", lambda m: replace(m, 4), value)

def has_indeterminate(value):
    return any(re.match(r"[0-9a-fA-F]+", m.group(1)) is None
               for m in re.finditer(r"\\[xu]([a-z0-9A-Z]{2}|[a-z0-9A-Z]{4})", value))

def byte_string(value):
    return upstream_json2bin(value).encode("utf-8", "surrogateescape")

def parse_adapter_output(raw, returncode=0):
    """Accept exactly one complete hex-byte record; retain transport failures."""
    if returncode:
        return None, "adapter_process_error"
    if not raw or not raw.endswith(b"\n") or raw.count(b"\n") != 1 or b"\r" in raw:
        return None, "malformed_or_truncated_adapter_output"
    try:
        record = raw[:-1].decode("ascii")
        if len(record) % 2 or any(c not in "0123456789abcdefABCDEF" for c in record):
            raise ValueError
        return bytes.fromhex(record), None
    except (ValueError, UnicodeDecodeError):
        return None, "malformed_adapter_output"

def decode_expected(case):
    """Classify expectation independently from whether this case asserts output."""
    if "output" not in case:
        return "not_asserted", None
    value = case["output"]
    if not isinstance(value, str):
        return "invalid_expected_output", None
    if has_indeterminate(value):
        return "indeterminate_expected_output", None
    return "assertable", byte_string(value)

def _same_json_value(left, right):
    """JSON structural equality without Python's bool/int equivalence."""
    if type(left) is not type(right):
        return False
    if isinstance(left, dict):
        return (left.keys() == right.keys() and
                all(_same_json_value(left[key], right[key]) for key in left))
    if isinstance(left, list):
        return len(left) == len(right) and all(_same_json_value(a, b) for a, b in zip(left, right))
    return left == right

def replay_bound_entry(source_bytes, source_identity, ordinal, declared_case, run_adapter):
    """Replay only a case structurally bound to its exact source occurrence.

    This is caller-side association, not source authenticity: callers supply the
    bytes and identity. Duplicate cases remain distinct because ordinal is exact.
    """
    if not isinstance(source_bytes, bytes):
        raise TypeError("source_bytes must be bytes")
    if not isinstance(source_identity, str) or not source_identity:
        raise ValueError("source_identity must be non-empty text")
    if type(ordinal) is not int or ordinal < 0:
        raise ValueError("ordinal must be a non-negative integer")
    try:
        cases = json.loads(source_bytes)
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ValueError("source bytes are not valid JSON") from error
    if not isinstance(cases, list) or ordinal >= len(cases):
        raise ValueError("ordinal is not a source case position")
    if not _same_json_value(cases[ordinal], declared_case):
        raise ValueError("declared case does not match source occurrence")
    return replay_entry({"source": source_identity, "ordinal": ordinal,
                         "case": declared_case}, run_adapter,
                        trusted_source_bytes=source_bytes)

def replay_entry(row, run_adapter, *, trusted_source_bytes=None):
    """Return one terminal ledger row, even when dispatch or transport fails.

    Callers may provide explicitly trusted, locally authored fixture bytes for
    an in-memory KAT. Otherwise provenance retains the historical file-backed
    behavior. The caller must bind the bytes to its declared source/position.
    """
    case = row["case"]
    if trusted_source_bytes is not None:
        if not isinstance(trusted_source_bytes, bytes):
            raise TypeError("trusted_source_bytes must be bytes")
        source_sha256 = hashlib.sha256(trusted_source_bytes).hexdigest()
    else:
        source_path = ROOT / row.get("source_path", row["source"])
        try:
            source_sha256 = hashlib.sha256(source_path.read_bytes()).hexdigest()
        except OSError:
            source_sha256 = None
    name, value = case.get("name"), case.get("input")
    observation = error = None
    result = {"stdout": b"", "stderr": b"", "returncode": None}
    dispatch_name = ALIASES.get(name, name)
    if dispatch_name not in SUPPORTED:
        error = "unsupported_transformation"
    elif not isinstance(value, str):
        error = "invalid_fixture_input"
    elif has_indeterminate(value):
        error = "indeterminate_upstream_json2bin"
    else:
        request = f"transform-{dispatch_name}\t{byte_string(value).hex()}\n".encode()
        result = run_adapter(request)
        if isinstance(result, tuple):  # Compatibility for small in-process KATs.
            result = {"stdout": result[0], "stderr": b"", "returncode": result[1]}
        raw = result.get("stdout", b"")
        returncode = result.get("returncode")
        observation, error = parse_adapter_output(raw, returncode or 0)
        if result.get("failure"):
            observation, error = None, result["failure"]
    expected = case.get("output")
    expected_state, expected_bytes = decode_expected(case)
    input_bytes = byte_string(value) if isinstance(value, str) and not has_indeterminate(value) else None
    verdict = ("not_asserted" if expected_state == "not_asserted" else
               "invalid_expectation" if expected_state == "invalid_expected_output" else
               "indeterminate_expectation" if expected_state == "indeterminate_expected_output" else
               "indeterminate_observation" if observation is None else
               "pass" if observation == expected_bytes else "fail")
    return {"id": f"transformations:{row['source']}#{row['ordinal']}", "category": "transformations", "source": row["source"], "ordinal": row["ordinal"], "source_sha256": source_sha256, "source_case": case, "input_hex": input_bytes.hex() if input_bytes is not None else None, "input_length": len(input_bytes) if input_bytes is not None else None, "input_sha256": hashlib.sha256(input_bytes).hexdigest() if input_bytes is not None else None, "conversion_evidence": "upstream_json2bin_v1" if input_bytes is not None else None, "expected_output_raw": expected, "expected_output_state": expected_state, "expected_output_hex": expected_bytes.hex() if expected_bytes is not None else None, "expected_output_length": len(expected_bytes) if expected_bytes is not None else None, "actual_output_hex": observation.hex() if observation is not None else None, "actual_output_length": len(observation) if observation is not None else None, "actual_identity": observation == input_bytes if observation is not None and input_bytes is not None else None, "execution_state": "observed" if observation is not None else "not_executed", "actual_equals_expected": observation == expected_bytes if observation is not None and expected_bytes is not None else None, "assertion": verdict, "adapter_error": error,
            "adapter_returncode": result.get("returncode") if dispatch_name in SUPPORTED and isinstance(value, str) and not has_indeterminate(value) else None,
            "adapter_stderr_base64": base64.b64encode(result.get("stderr", b"")).decode("ascii") if dispatch_name in SUPPORTED and isinstance(value, str) and not has_indeterminate(value) else None,
            "adapter_stdout_base64": base64.b64encode(raw).decode("ascii") if dispatch_name in SUPPORTED and isinstance(value, str) and not has_indeterminate(value) else None}

def write_results(output, path):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("".join(json.dumps(x, ensure_ascii=True) + "\n" for x in output), encoding="utf-8")

def run_adapter(request):
    """Run the adapter, converting process startup and timeout faults to rows."""
    try:
        proc = subprocess.run(["cargo", "run", "--locked", "--quiet", "-p", "modsec-unit-replay"], cwd=ROOT, input=request, capture_output=True, timeout=60)
        return {"stdout": proc.stdout, "stderr": proc.stderr, "returncode": proc.returncode}
    except OSError as exc:
        return {"stdout": b"", "stderr": str(exc).encode(), "returncode": None, "failure": "adapter_launch_error"}
    except subprocess.TimeoutExpired as exc:
        stdout, stderr = exc.stdout or b"", exc.stderr or b""
        return {"stdout": stdout.encode() if isinstance(stdout, str) else stdout,
                "stderr": stderr.encode() if isinstance(stderr, str) else stderr,
                "returncode": None, "failure": "adapter_timeout"}

INVENTORY = ROOT / "verification/unit-inventory/cases.jsonl"
SUPPORTED = {"none", "lowercase", "uppercase", "utf8toUnicode", "trim", "trimLeft", "trimRight", "compressWhitespace", "cmdLine", "removeWhitespace", "removeNulls", "replaceNulls", "urlDecode", "urlDecodeUni", "hexEncode", "sha1", "md5", "htmlEntityDecode", "jsDecode", "escapeSeqDecode", "cssDecode", "normalizePath", "normalizePathWin", "base64Decode", "base64DecodeExt", "base64Encode", "length", "replaceComments", "removeComments", "removeCommentsChar", "parityEven7bit", "parityOdd7bit", "parityZero7bit"}

# Official fixtures retain their upstream names. Resolve only aliases whose
# implementations are already present; do not rewrite source metadata.
ALIASES = {"cmd_line": "cmdLine", "normalisePath": "normalizePath",
           "normalisePathWin": "normalizePathWin"}

def main():
    entries = [json.loads(line) for line in INVENTORY.read_text(encoding="utf-8").split("\n") if line]
    entries = [row for row in entries if row["category"] == "transformations"]
    output = [replay_entry(row, run_adapter) for row in entries]
    path = ROOT / "verification/unit-replay/results/transformations.jsonl"
    write_results(output, path)
    from collections import Counter
    print(json.dumps({"total": len(output), **Counter(x["assertion"] for x in output), "unsupported": sum(x["adapter_error"] == "unsupported_transformation" for x in output), "result": str(path)}, sort_keys=True))

if __name__ == "__main__":
    main()
