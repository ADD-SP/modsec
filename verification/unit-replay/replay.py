#!/usr/bin/env python3
"""Replay tracked operator inventory through the Rust byte/numeric adapter."""
import argparse
import base64
import json
import hashlib
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
INVENTORY = ROOT / "verification/unit-inventory/cases.jsonl"
SUPPORTED = {"ipMatch", "validateByteRange", "validateUrlEncoding", "validateUtf8Encoding", "beginsWith", "contains", "containsWord", "strmatch", "endsWith", "within", "streq", "eq", "gt", "ge", "lt", "le", "pm", "rx", "rxGlobal", "noMatch", "unconditionalMatch"}
ADAPTER_ERRORS = {"invalid_hex_length", "invalid_hex", "adapter_field_count", "not_supported_operator", "invalid_byte_range_parameter", "invalid_ipmatch_parameter", "invalid_phrase_parameter", "invalid_regex_parameter", "regex_match_error"}


def encode(value):
    if not isinstance(value, str):
        return None
    # UnitTest assigns YAJL_GET_STRING (a C string) to std::string.
    return value.split("\0", 1)[0].encode("utf-8").hex()


def upstream_input(value):
    r"""Match unit_test.cc: convert input \xHH and \uHHHH after JSON decoding."""
    import re
    if not isinstance(value, str):
        return None
    # C-string construction occurs before json2bin; a JSON NUL truncates,
    # whereas a literal backslash-x00 decoded below remains an input byte.
    value = value.split("\0", 1)[0]
    unresolved = False
    def replace(match, width):
        nonlocal unresolved
        digits = re.match(r"[0-9a-fA-F]+", match.group(1))
        # Native sscanf reads an uninitialized value for malformed tokens;
        # do not fabricate bytes in that case.
        if digits is None:
            unresolved = True
            return match.group(0)
        byte = int(digits.group(0)[:width], 16) & 0xff
        return chr(byte if byte < 128 else 0xdc00 + byte)
    value = re.sub(r"\\x([a-z0-9A-Z]{2})", lambda m: replace(m, 2), value)
    value = re.sub(r"\\u([a-z0-9A-Z]{4})", lambda m: replace(m, 4), value)
    if unresolved:
        return None
    return value.encode("utf-8", "surrogateescape").hex()


def inventory_rows():
    # Split only on JSONL's LF delimiter; str.splitlines also splits Unicode
    # NEL/line-separator characters that may occur inside JSON string data.
    for line in INVENTORY.read_text(encoding="utf-8").split("\n"):
        if not line:
            continue
        item = json.loads(line)
        if item["category"] != "operators":
            continue
        case = item["case"]
        item = {**item, "original_ordinal_zero_based": item.get("ordinal")}
        yield item, case


def _safe_source_path(source):
    # Snapshot paths are identifiers only; they are never opened as filesystem paths.
    if not isinstance(source, str) or not source.startswith("operators/") or \
            source.endswith("/"):
        return False
    return source.endswith(".json") and all(part not in ("", ".", "..") for part in source.split("/"))


def snapshot_rows(snapshot_path):
    """Bind inventory positions to explicit immutable source bytes in a supplied snapshot."""
    inventory = list(inventory_rows())
    try:
        snapshot = json.loads(snapshot_path.read_bytes())
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise ValueError("source_snapshot_unavailable: unreadable snapshot") from exc
    records = snapshot.get("sources") if isinstance(snapshot, dict) else None
    if not isinstance(records, list):
        raise ValueError("source_snapshot_unavailable: expected sources array")
    grouped = {}
    for record in records:
        if not isinstance(record, dict) or record.get("category") != "operators" or not _safe_source_path(record.get("source")):
            continue
        grouped.setdefault(record["source"], []).append(record)
    for meta, case in inventory:
        src = meta.get("source")
        matches = grouped.get(src, [])
        if len(matches) != 1:
            yield {**meta, "source_sha256": None}, case, "source_snapshot_unavailable: missing_or_ambiguous_source"
            continue
        record = matches[0]
        try:
            raw = base64.b64decode(record["bytes_base64"], validate=True)
            digest = hashlib.sha256(raw).hexdigest()
            if digest != record.get("sha256"):
                raise ValueError("digest mismatch")
            parsed = json.loads(raw)
            cases = parsed if isinstance(parsed, list) else parsed.get("cases") if isinstance(parsed, dict) else None
            # `ordinal` remains the historical 1-based entry point. New
            # inventory rows carry an explicitly named zero-based position;
            # never guess a convention from the numeric value.
            if "original_ordinal_zero_based" in meta:
                ordinal = meta["original_ordinal_zero_based"]
            else:
                legacy = meta.get("ordinal")
                ordinal = legacy - 1 if type(legacy) is int and legacy > 0 else None
            if not isinstance(cases, list) or type(ordinal) is not int or ordinal < 0 or ordinal >= len(cases):
                raise ValueError("ordinal unavailable")
            source_case = cases[ordinal]
            # The digest-authenticated source bytes and explicit ordinal bind
            # each row. A per-record `case` field is legacy single-entry
            # metadata; when supplied it must agree, but is not required for
            # multi-entry source snapshots.
            if source_case != case or ("case" in record and record["case"] != case):
                raise ValueError("case differs")
        except (KeyError, ValueError, TypeError, UnicodeDecodeError, json.JSONDecodeError):
            yield {**meta, "source_sha256": None}, case, "source_snapshot_unavailable: changed_or_invalid_evidence"
            continue
        yield {**meta, "source_sha256": digest}, case, None


def decode_expectation(raw):
    # The upstream fixtures encode booleans as JSON integers 0/1. Reject
    # Python's bool-as-int subclassing and all other JSON values explicitly.
    if type(raw) is int and raw in (0, 1):
        return bool(raw), None
    return None, "invalid_data_expectation"


def expectation_state(case):
    """Classify the source expectation without conflating JSON types."""
    if "ret" not in case:
        return "missing"
    raw = case["ret"]
    if raw is None:
        return "null"
    if type(raw) is int and raw in (0, 1):
        return "declared"
    if type(raw) is bool or isinstance(raw, str):
        return "unsupported"
    return "malformed"


def parse_stream_response(raw, returncode=0):
    """Parse one complete wire record, including its required LF terminator."""
    if returncode or not raw:
        return {"observation": None, "adapter_error": "adapter_process_error"}
    if isinstance(raw, str):
        raw = raw.encode("utf-8")
    if not raw.endswith(b"\n") or raw.count(b"\n") != 1 or raw.endswith(b"\r\n"):
        return {"observation": None, "adapter_error": "malformed_adapter_output"}
    record = raw[:-1]
    if record in (b"observed\t0", b"observed\t1"):
        return {"observation": record.endswith(b"1"), "adapter_error": None}
    if record.startswith(b"observed\t"):
        return {"observation": None, "adapter_error": "malformed_adapter_output"}
    try:
        candidate = record.decode("ascii")
    except UnicodeDecodeError:
        candidate = ""
    error = candidate if candidate in ADAPTER_ERRORS else "malformed_adapter_output"
    return {"observation": None, "adapter_error": error}


def parse_batch_response(raw, expected_count, returncode=0):
    if returncode:
        raise RuntimeError("adapter failed")
    if isinstance(raw, str):
        raw = raw.encode("utf-8")
    if expected_count == 0:
        if raw:
            raise RuntimeError("adapter output cardinality/framing mismatch")
        return []
    if not raw.endswith(b"\n") or raw.count(b"\n") != expected_count or b"\r" in raw:
        raise RuntimeError("adapter output cardinality/framing mismatch")
    parsed = []
    for record in raw[:-1].split(b"\n"):
        if record in (b"observed\t0", b"observed\t1"):
            parsed.append({"observation": record.endswith(b"1"), "adapter_error": None})
        elif record.startswith(b"observed\t"):
            parsed.append({"observation": None, "adapter_error": "malformed_adapter_output"})
        else:
            try:
                candidate = record.decode("ascii")
            except UnicodeDecodeError:
                candidate = ""
            error = candidate if candidate in ADAPTER_ERRORS else "malformed_adapter_output"
            parsed.append({"observation": None, "adapter_error": error})
    return parsed


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--mode", choices=("stream", "batch"), default="batch")
    parser.add_argument("--source-snapshot", required=True, type=Path,
                        help="explicit JSON snapshot with category/source/sha256/bytes_base64/case records")
    args = parser.parse_args()
    entries = [entry if len(entry) == 3 else (*entry, None) for entry in snapshot_rows(args.source_snapshot)]
    requests, results = [], {}
    for index, (meta, case, unavailable) in enumerate(entries):
        if unavailable:
            results[index] = {"observation": None, "adapter_error": unavailable}
            continue
        op, inp, param = case.get("name"), upstream_input(case.get("input", "")), encode(case.get("param"))
        if op not in SUPPORTED:
            results[index] = {"observation": None, "adapter_error": "unsupported_operator"}
        elif inp is None or param is None:
            results[index] = {"observation": None, "adapter_error": "invalid_data_non_string_input_or_parameter"}
        else:
            requests.append((index, f"{op}\t{inp}\t{param}\n"))
    binary = ["cargo", "run", "--locked", "--quiet", "-p", "modsec-unit-replay"]
    if args.mode == "batch":
        try:
            proc = subprocess.run(binary, cwd=ROOT, input="".join(x[1] for x in requests).encode(), capture_output=True)
        except (OSError, subprocess.TimeoutExpired) as exc:
            # Invocation/collection failure invalidates positional association.
            stderr, stdout = getattr(exc, "stderr", None), getattr(exc, "stdout", None)
            if isinstance(stderr, str): stderr = stderr.encode("utf-8", errors="replace")
            if isinstance(stdout, str): stdout = stdout.encode("utf-8", errors="replace")
            for index, _ in requests:
                results[index] = {"observation": None, "adapter_error": "adapter_invocation_error",
                                  "adapter_returncode": None,
                                  "adapter_stderr": stderr.decode("utf-8", errors="replace") if stderr is not None else str(exc),
                                  "adapter_stdout_base64": base64.b64encode(stdout or b"").decode("ascii")}
        else:
            try:
                outputs = parse_batch_response(proc.stdout, len(requests), proc.returncode)
            except RuntimeError:
                # A failed process or invalid cardinality means no row can be safely associated.
                category = "adapter_process_error" if proc.returncode else "adapter_cardinality_error"
                for index, _ in requests:
                    results[index] = {"observation": None, "adapter_error": category,
                                      "adapter_returncode": proc.returncode,
                                      "adapter_stderr": proc.stderr.decode("utf-8", errors="replace"),
                                      "adapter_stdout_base64": base64.b64encode(proc.stdout).decode("ascii")}
            else:
                for (index, _), output in zip(requests, outputs):
                    results[index] = {**output, "adapter_returncode": proc.returncode,
                                      "adapter_stderr": None,
                                      "adapter_stdout_base64": base64.b64encode(proc.stdout).decode("ascii")}
    else:
        for index, request in requests:
            try:
                proc = subprocess.run(binary, cwd=ROOT, input=request.encode(), capture_output=True, timeout=60)
                results[index] = {**parse_stream_response(proc.stdout, proc.returncode),
                                  "adapter_returncode": proc.returncode,
                                  "adapter_stderr": proc.stderr.decode("utf-8", errors="replace"),
                                  "adapter_stdout_base64": base64.b64encode(proc.stdout).decode("ascii")}
            except (OSError, subprocess.TimeoutExpired) as exc:
                stdout, stderr = getattr(exc, "stdout", None) or b"", getattr(exc, "stderr", None) or b""
                if isinstance(stdout, str): stdout = stdout.encode("utf-8", errors="replace")
                if isinstance(stderr, str): stderr = stderr.encode("utf-8", errors="replace")
                results[index] = {"observation": None,
                                  "adapter_error": "adapter_timeout" if isinstance(exc, subprocess.TimeoutExpired) else "adapter_invocation_error",
                                  "adapter_returncode": None,
                                  "adapter_stderr": stderr.decode("utf-8", errors="replace") or str(exc),
                                  "adapter_stdout_base64": base64.b64encode(stdout).decode("ascii")}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    counts = {"total": len(entries), "supported": 0, "unsupported": 0, "invalid_data": 0,
              "observed": 0, "assertion_pass": 0, "assertion_fail": 0, "missing": 0}
    with args.output.open("w", encoding="utf-8") as out:
        for index, (meta, case, _) in enumerate(entries):
            result = results.get(index, {"observation": None, "adapter_error": "missing_adapter_result"})
            observation = result["observation"]
            error = result["adapter_error"]
            expected_raw = case.get("ret")
            expected_state = expectation_state(case)
            expected, expectation_error = decode_expectation(expected_raw)
            if expected_state == "missing":
                expectation_error = "missing_expectation"
            elif expected_state == "null":
                expectation_error = "null_expectation"
            elif expected_state in ("unsupported", "malformed"):
                expectation_error = f"{expected_state}_expectation"
            if expectation_error:
                verdict = "invalid_expectation"
            else:
                verdict = (("pass" if observation == expected else "fail")
                           if observation is not None and error is None else "not_asserted")
            counts["supported" if case.get("name") in SUPPORTED else "unsupported"] += 1
            if error and error.startswith("invalid_data"): counts["invalid_data"] += 1
            counts["observed"] += observation is not None
            counts["missing"] += error == "missing_adapter_result"
            counts["assertion_pass"] += verdict == "pass"
            counts["assertion_fail"] += verdict == "fail"
            ordinal = meta.get("original_ordinal_zero_based", meta["ordinal"])
            out.write(json.dumps({"id": f"{meta['category']}:{meta['source']}#{ordinal}",
                "category": meta["category"], "source": meta["source"], "ordinal": ordinal,
                "original_ordinal_zero_based": ordinal,
                "source_sha256": meta.get("source_sha256"), "case": case,
                "input": case.get("input"), "param": case.get("param"),
                "effective_input_hex": upstream_input(case.get("input", "")),
                "effective_input_sha256": (hashlib.sha256(bytes.fromhex(upstream_input(case.get("input", "")))).hexdigest()
                    if upstream_input(case.get("input", "")) is not None else None),
                "effective_param_hex": encode(case.get("param")),
                "conversion_evidence": "unit_test_upstream_input_cstr_v2+utf8_param_cstr_v2",
                "expected_raw": expected_raw,
                "expected_state": expected_state,
                "expected": expected, "observation": observation, "assertion": verdict,
                "assertion_error": expectation_error,
                "adapter_error": error,
                "adapter_returncode": result.get("adapter_returncode"),
                "adapter_stderr": result.get("adapter_stderr"),
                "adapter_stdout_base64": result.get("adapter_stdout_base64")}, ensure_ascii=True) + "\n")
    print(json.dumps({"mode": args.mode, **counts, "artifact": str(args.output)}, sort_keys=True))

if __name__ == "__main__":
    try: main()
    except (OSError, ValueError, RuntimeError) as exc:
        print(f"unit replay failed: {exc}", file=sys.stderr)
        sys.exit(2)
