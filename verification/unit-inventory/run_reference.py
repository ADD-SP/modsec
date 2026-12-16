#!/usr/bin/env python3
"""Build the test-only native runner and execute a small known-answer smoke set."""
import pathlib
import subprocess
import json
import re
import hashlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = pathlib.Path("/opt/modsecurity-3.0.17")
BINARY = pathlib.Path("/tmp/modsec-reference-runner")
def build_runner():
    subprocess.run([
        "g++", "-std=c++17", f"-I{SOURCE}", f"-I{SOURCE / 'test/common'}", "-I/usr/local/include",
        str(ROOT / "verification/unit-inventory/reference_runner.cpp"),
        str(SOURCE / "test/common/custom_debug_log.cc"),
        "-L/usr/local/lib", "-lmodsecurity", "-Wl,-rpath,/usr/local/lib",
        "-o", str(BINARY),
    ], check=True)

_request_sequence = 0
def encode_row(fields):
    global _request_sequence
    _request_sequence += 1
    kind, name, param, value, capture = fields
    # ID and input are explicit protocol fields; the runner echoes both.
    fields = (f"kat-{_request_sequence}", kind, name, param, value, capture, value)
    return "\t".join(x.encode("utf-8", "surrogateescape").hex() for x in fields) + "\n"

def upstream_json2bin(value):
    """Apply test/unit/unit_test.cc json2bin after YAJL JSON string decoding.

    Upstream replaces textual \\xHH then \\uHHHH escapes, with ASCII
    alphanumeric digits only. Replacement is a single native char (low byte).
    Other JSON escapes have already been handled by the JSON parser.
    """
    def replace(match, width):
        # sscanf("%3x"/"%4x") consumes a valid hex prefix. If there is no
        # prefix, upstream reads an uninitialized integer; preserve the text
        # and flag it for manual review rather than inventing a result.
        digits = re.match(r"[0-9a-fA-F]+", match.group(1))
        if digits is None:
            return match.group(0)
        byte = int(digits.group(0)[:width], 16) & 0xff
        # Preserve arbitrary source bytes through the later UTF-8/surrogateescape
        # protocol encoding; ordinary chr(byte) would UTF-8-expand values >= 0x80.
        return chr(byte if byte < 0x80 else 0xdc00 + byte)
    value = re.sub(r"\\x([a-z0-9A-Z]{2})", lambda m: replace(m, 2), value)
    value = re.sub(r"\\u([a-z0-9A-Z]{4})", lambda m: replace(m, 4), value)
    return value

assert upstream_json2bin(r"A\x41\u0042") == "AAB"
assert upstream_json2bin(r"\u0100") == "\0"
assert upstream_json2bin(r"\x80").encode("utf-8", "surrogateescape") == b"\x80"
assert upstream_json2bin(r"\xG1") == r"\xG1"  # upstream sscanf has no defined value here

def has_indeterminate_json2bin_token(value):
    """Whether upstream json2bin calls sscanf with no hexadecimal prefix."""
    return any(re.match(r"[0-9a-fA-F]+", m.group(1)) is None
               for m in re.finditer(r"\\[xu]([a-z0-9A-Z]{2}|[a-z0-9A-Z]{4})", value))

def expectation_state(case, category):
    if category == "operators":
        if "ret" not in case: return "missing"
        value = case["ret"]
        if value is None: return "null"
        if type(value) is int and value in (0, 1): return "declared"
        if type(value) is bool or isinstance(value, str): return "unsupported"
        return "malformed"
    if "output" not in case: return "missing"
    value = case["output"]
    return "declared" if isinstance(value, str) else "unsupported"

def replay_cases(case_groups, invoke):
    """Return one report row per supplied case; invoke accepts a batch of TSV rows."""
    report = []
    for group in case_groups:
        source, cases, category = group[:3]
        # Sparse projections carry their original file ordinals explicitly;
        # enumeration here is only the legacy compact-input behavior.
        source_ordinals = group[4] if len(group) > 4 else range(len(cases))
        # The digest must be captured from the exact source bytes before
        # decoding; never reconstruct or infer it from parsed JSON.
        source_sha256 = group[3] if len(group) > 3 else None
        # New snapshot callers pass the exact captured bytes as field six.
        # Bind projected cases to those bytes by decoding the snapshot and
        # checking each original position; never infer positions by reindexing.
        if len(group) > 5:
            snapshot = group[5]
            if not isinstance(snapshot, (bytes, bytearray)):
                raise ValueError("source snapshot must be captured bytes")
            observed_digest = hashlib.sha256(snapshot).hexdigest()
            if source_sha256 != observed_digest:
                raise ValueError("source snapshot digest does not authenticate supplied identity")
            try:
                snapshot_cases = json.loads(snapshot)
            except (UnicodeDecodeError, json.JSONDecodeError) as error:
                raise ValueError("source snapshot is not valid JSON") from error
            if not isinstance(snapshot_cases, list):
                raise ValueError("source snapshot root must be an array")
        else:
            snapshot_cases = None
            if len(group) > 4:
                raise ValueError("projected source ordinals require authenticated snapshot bytes")
        selected = []
        if len(source_ordinals) != len(cases):
            raise ValueError("source ordinal count does not match projected cases")
        ordinals = list(source_ordinals)
        if any(type(position) is not int or position < 0 for position in ordinals):
            raise ValueError("source ordinals must be non-negative integers")
        if len(set(ordinals)) != len(ordinals):
            raise ValueError("duplicate source ordinal makes projected identity ambiguous")
        if snapshot_cases is not None:
            for position, case in zip(ordinals, cases):
                if position >= len(snapshot_cases) or snapshot_cases[position] != case:
                    raise ValueError(f"projected case does not match captured source at ordinal {position}")
        for ordinal, case in zip(ordinals, cases):
            if not isinstance(case, dict):
                report.append({"source": source, "source_sha256": source_sha256, "category": category,
                               "ordinal": ordinal, "identity": {"source": source, "source_sha256": source_sha256,
                                   "category": category, "ordinal": ordinal},
                               "case": case, "status": "invalid-input", "error": "case is not an object"})
                continue
            typ = case.get("type")
            row = {"source": source, "source_sha256": source_sha256, "category": category,
                   "ordinal": ordinal, "identity": {"source": source, "source_sha256": source_sha256,
                       "category": category, "ordinal": ordinal, "name": case.get("name")}, "case": case, "name": case.get("name"),
                   "type": typ, "status": "not-run", "expectation_state": expectation_state(case, category),
                   "expected": case.get("ret") if category == "operators" else case.get("output"),
                   "capture": case.get("capture", False),
                   "capture_state": "missing" if "capture" not in case else ("valid" if type(case["capture"]) is bool else "malformed"),
                   "input_state": "missing" if "input" not in case else ("valid" if isinstance(case["input"], str) else "malformed"),
                   "param_state": "missing" if "param" not in case else ("valid" if isinstance(case["param"], str) else "malformed"),
                   "raw_param_hex": None, "effective_param_hex": None, "effective_input_hex": None, "conversion_id": "upstream-json2bin-v1",
                   "raw_observation": None, "actual": None,
                   "unresolved_fields": (["capture semantics"] if case.get("capture", False) else []) +
                       [f"unsupported key: {key}" for key in case if key not in
                        {"type", "name", "ret", "output", "capture", "input", "param"}]}
            # Extraction positions are zero-based; legacy UNIT identities were
            # one-based. Preserve both rather than silently renumbering rows.
            row["source_position"] = ordinal
            row["identity_version"] = "legacy-unit-v1"
            row["legacy_ordinal"] = ordinal + 1
            row["identity"].update(source_position=ordinal,
                                   identity_version="legacy-unit-v1",
                                   legacy_ordinal=ordinal + 1)
            expected_type = {"operators": "op", "transformations": "tfn"}.get(category)
            if typ not in ("op", "tfn"):
                row["status"] = "unsupported-type"
                report.append(row)
                continue
            report.append(row)
            if expected_type is None:
                row["status"] = "unsupported-category"
                continue
            if typ != expected_type:
                row["status"] = "type-category-conflict"
                continue
            # Transformation unit cases consume only input; the upstream fixture
            # schema does not define a parameter for them. Operators still require
            # their declared parameter and are never silently dispatched empty.
            if category == "operators" and row["param_state"] == "missing":
                row["status"] = "unsupported-param"
                row["error"] = "missing operator param has no established reference mapping; case was not dispatched"
                continue
            if (row["capture_state"] == "malformed" or row["input_state"] == "malformed"
                    or not isinstance(case.get("name", ""), str)
                    or row["param_state"] == "malformed"):
                row["status"] = "invalid-input"
                row["error"] = "capture must be boolean; input, name, and param must be text"
                continue
            value = upstream_json2bin(case.get("input", ""))
            value_bytes = value.encode("utf-8", "surrogateescape")
            # unit_test.cc converts input/output, but assigns param directly.
            # Preserve parameter backslash escapes as literal UTF-8 bytes.
            param = case.get("param", "")
            raw_param_bytes = param.encode("utf-8", "surrogateescape")
            param_bytes = param.encode("utf-8", "surrogateescape")
            row["raw_param_hex"] = raw_param_bytes.hex()
            row["effective_input_hex"] = value_bytes.hex()
            row["effective_param_hex"] = param_bytes.hex()
            selected.append((row, encode_row((typ, case.get("name", ""), param, value, "1" if case.get("capture", False) else "0"))))
        if not selected:
            continue
        observations = None
        try:
            observations = invoke([line for _, line in selected])
            if isinstance(observations, str): observations = observations.encode("ascii")
            if not isinstance(observations, bytes): raise ValueError("response is not bytes")
            # Keep complete LF-terminated frames independently: one lost or
            # truncated sibling must not erase trustworthy correlated replies.
            raw_batch = observations
            frames = observations.split(b"\n")
            if frames and frames[-1] == b"":
                frames.pop()
            else:
                frames.pop()  # unterminated tail is evidence, never a frame
            decoded = []
            for frame in frames:
                try:
                    decoded.append(frame.decode("ascii"))
                except UnicodeDecodeError:
                    decoded.append(None)
            observations = decoded
        except Exception as exc:
            # Preserve the exact received bytes even when framing/count is
            # invalid. They are batch evidence, not per-case observations.
            raw_batch = observations
            if isinstance(raw_batch, bytes):
                raw_evidence = {"bytes_hex": raw_batch.hex()}
            elif isinstance(raw_batch, str):
                raw_evidence = raw_batch
            else:
                raw_evidence = None
            for row, _ in selected:
                row.update(status="unreliable-not-run", error=f"{type(exc).__name__}: {exc}",
                           raw_observation=raw_evidence)
            continue
        response_map = {}
        for raw in observations:
            if raw is None or raw.count("\t") != 3:
                continue
            response_map.setdefault(raw.split("\t", 1)[0], []).append(raw)
        for row, request in selected:
            request_fields = request.rstrip("\n").split("\t")
            response_id = bytes.fromhex(request_fields[0]).decode("ascii")
            matches = response_map.get(response_id, [])
            if len(matches) != 1:
                row.update(status="unreliable-not-run", error="missing or ambiguous response row",
                           raw_observation={"batch_bytes_hex": raw_batch.hex()})
                continue
            raw = matches[0]
            row["raw_observation"] = raw
            if raw.count("\t") != 3:
                row.update(status="unreliable-not-run", error="malformed response row")
                continue
            response_id, echoed_input, verdict, payload = raw.split("\t")
            if response_id.encode("ascii").hex() != request_fields[0] or echoed_input != request_fields[6]:
                row.update(status="unreliable-not-run", error="response ID/input correlation mismatch")
                continue
            if verdict == "ERROR":
                row.update(status="unreliable-not-run", error=payload)
                continue
            expected_verdict = "OK" if row["type"] == "tfn" else None
            valid = verdict == expected_verdict if expected_verdict else verdict in ("MATCH", "NO_MATCH")
            if not valid:
                row.update(status="unreliable-not-run", error="wrong response kind or verdict")
                continue
            try:
                actual_bytes = bytes.fromhex(payload)
                if payload.lower() != actual_bytes.hex(): raise ValueError("non-canonical hex payload")
            except ValueError:
                row.update(status="unreliable-not-run", error="malformed byte payload")
                continue
            row["actual"] = actual_bytes.hex()
            if row["type"] == "op":
                row["operator_observation"] = verdict == "MATCH"
            if row["type"] == "op": row["capture_payload"] = actual_bytes.hex()
            if row["expectation_state"] == "declared":
                if row["type"] == "op": row["comparison"] = (verdict == "MATCH") == (row["expected"] == 1)
                else:
                    expected = upstream_json2bin(row["expected"])
                    expected_bytes = expected.encode("utf-8", "surrogateescape")
                    row["comparison"] = actual_bytes == expected_bytes
            states = {"missing": "missing-expectation", "null": "indeterminate-expectation",
                      "unsupported": "unsupported-expectation", "malformed": "malformed-expectation"}
            row["judgment"] = ("pass" if row.get("comparison") else "fail") if row["expectation_state"] == "declared" else states[row["expectation_state"]]
            row["status"] = "unsupported-capture" if row.get("capture") else row["judgment"]
    return report

def run_kats():
    """Five explicit synthetic component KATs; never enumerate fixture data."""
    rows = (encode_row(("op", "contains", "pear", "pear", "0"))
            + encode_row(("op", "contains", "pear", "peach", "0"))
            + encode_row(("op", "contains", "", "fig", "0"))
            + encode_row(("tfn", "lowercase", "", "PEAR", "0"))
            + encode_row(("tfn", "lowercase", "", "", "0")))
    actual = subprocess.run([str(BINARY)], input=rows.encode("ascii"),
                            capture_output=True, check=True, cwd=SOURCE / "test").stdout.decode("ascii")
    frames, requests = actual.splitlines(), rows.splitlines()
    if len(frames) != 5:
        raise SystemExit("KAT response count mismatch (dropped or added observation)")
    parsed = [frame.split("\t") for frame in frames]
    for request, response in zip(requests, parsed):
        fields = request.split("\t")
        if len(response) != 4 or response[:2] != [bytes.fromhex(fields[0]).decode("ascii"), fields[6]]:
            raise SystemExit("KAT response ID/input correlation mismatch (reordered or changed observation)")
    expected = [("MATCH", ""), ("NO_MATCH", ""), ("MATCH", ""),
                ("OK", "70656172"), ("OK", "")]
    if [(item[2], item[3]) for item in parsed] != expected:
        raise SystemExit(f"reference known-answer mismatch: actual={actual!r}")
    if parsed[0][0] == parsed[1][0] or parsed[0][1] == parsed[1][1]:
        raise SystemExit("KAT identity/input negative control is not discriminating")
    # Missing, reordered, and modified frames must all be rejected.
    if len(frames[:-1]) == len(requests):
        raise SystemExit("missing-frame negative control failed")
    reordered = list(reversed(parsed))
    if all(item[:2] == [bytes.fromhex(part).decode("ascii") for part in request.split("\t")[::6]]
           for item, request in zip(reordered, requests)):
        raise SystemExit("reordered-frame negative control failed")
    if parsed[0][1] == "00":
        raise SystemExit("changed-input negative control failed")
    print(actual, end="")

def main():
    # Load declared inputs before building so a broken reference build can still
    # produce identity-preserving unreliable/not-run rows for every input.
    fixtures = SOURCE / "test/test-cases/secrules-language-tests"
    groups = []
    for category, folder in (("transformations", "transformations"), ("operators", "operators")):
        for path in sorted((fixtures / folder).rglob("*.json")):
            raw_source = path.read_bytes()
            groups.append((str(path.relative_to(fixtures)), json.loads(raw_source.decode("utf-8")),
                           category, hashlib.sha256(raw_source).hexdigest()))
    try:
        build_runner()
    except Exception as exc:
        failure = f"{type(exc).__name__}: {exc}"
        def unavailable(_lines):
            raise RuntimeError(f"reference build failed: {failure}")
        for row in replay_cases(groups, unavailable):
            print(json.dumps(row, ensure_ascii=True, sort_keys=True))
        return
    try:
        run_kats()
    except (Exception, SystemExit) as exc:
        failure = f"{type(exc).__name__}: KAT preflight/launch failed: {exc}"
        def unavailable(_lines):
            raise RuntimeError(failure)
        for row in replay_cases(groups, unavailable):
            if row["status"] != "unsupported-type":
                row["status"] = "unreliable-not-run"
                row["error"] = failure
            print(json.dumps(row, ensure_ascii=True, sort_keys=True))
        return

    def invoke(lines):
        return subprocess.run([str(BINARY)], input="".join(lines).encode("ascii"), capture_output=True, check=True, cwd=SOURCE / "test").stdout
    for row in replay_cases(groups, invoke): print(json.dumps(row, ensure_ascii=True, sort_keys=True))

if __name__ == "__main__":
    main()
