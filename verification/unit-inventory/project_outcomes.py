#!/usr/bin/env python3
"""Pure, fail-closed projection of prepared unit outcome records onto discovery."""
import argparse
import copy
import hashlib
import json
import re
from collections import defaultdict
from pathlib import Path


def _upstream_bytes(value):
    """Reproduce unit_test.cc json2bin for determinate ASCII escape tokens.

    Return None when sscanf would have no hexadecimal prefix; its native
    destination is then indeterminate and cannot be used as evidence.
    """
    if not isinstance(value, str):
        return None
    def replace(match, width):
        digits = re.match(r"[0-9a-fA-F]+", match.group(1))
        if digits is None:
            raise ValueError("indeterminate upstream escape")
        byte = int(digits.group(0)[:width], 16) & 0xff
        return chr(byte if byte < 128 else 0xdc00 + byte)
    try:
        value = re.sub(r"\\x([a-zA-Z0-9]{2})", lambda m: replace(m, 2), value)
        value = re.sub(r"\\u([a-zA-Z0-9]{4})", lambda m: replace(m, 4), value)
    except ValueError:
        return None
    # A single upstream char is a byte, not a UTF-8 scalar expansion.
    return value.encode("utf-8", "surrogateescape")


def load_jsonl(path):
    rows = []
    for line_no, line in enumerate(Path(path).read_text(encoding="utf-8").splitlines(), 1):
        try:
            value = json.loads(line)
            if not isinstance(value, dict):
                raise ValueError("row is not an object")
            rows.append(value)
        except (json.JSONDecodeError, ValueError) as exc:
            rows.append({"_invalid_line": line_no, "_error": str(exc)})
    return rows


def identity(row):
    category, path, ordinal = row.get("category"), row.get("source"), row.get("ordinal")
    if (not isinstance(category, str) or not isinstance(path, str) or
            Path(path).is_absolute() or ".." in Path(path).parts or
            type(ordinal) is not int or ordinal < 0):
        return None
    return category, path, ordinal


def _typed_json_equal(left, right):
    """JSON structural equality without Python's bool/int equivalence."""
    if type(left) is not type(right):
        return False
    if isinstance(left, dict):
        return (left.keys() == right.keys() and
                all(_typed_json_equal(left[key], right[key]) for key in left))
    if isinstance(left, list):
        return len(left) == len(right) and all(_typed_json_equal(a, b) for a, b in zip(left, right))
    return left == right


def project(discovery, outcomes, bindings=None):
    """Rows retain originals; a pass requires typed, hash-bound operator evidence.

    bindings maps outcome row IDs to an explicit relative source path when that
    outcome lacks source_sha256. It never supplies a category or ordinal.
    """
    bindings = bindings or {}
    positions = defaultdict(list)
    unresolved = []
    # The extractor's authoritative schema nests cases under files. Keep the
    # file/case originals intact while projecting their stable source identity.
    if isinstance(discovery, dict) and isinstance(discovery.get("files"), list):
        for file_record in discovery["files"]:
            if not isinstance(file_record, dict):
                unresolved.append(file_record)
                continue
            cases = file_record.get("cases")
            if not isinstance(cases, list) or file_record.get("status") != "discovered":
                unresolved.append(file_record)
                if not isinstance(cases, list):
                    continue
            for case_record in cases:
                if not isinstance(case_record, dict):
                    unresolved.append({"file": file_record, "case": case_record})
                    continue
                cid = case_record.get("identity")
                if not isinstance(cid, dict):
                    unresolved.append({"file": file_record, "case": case_record})
                    continue
                row = {"category": file_record.get("category"),
                       "source": cid.get("relative_path"), "ordinal": cid.get("ordinal"),
                       "sha256": cid.get("sha256", file_record.get("sha256")),
                       "case": case_record.get("case", case_record), "discovery_file": file_record,
                       "discovery_case": case_record}
                key = identity(row)
                if key is None:
                    unresolved.append({"file": file_record, "case": case_record})
                elif case_record.get("status") != "discovered":
                    # The ordinal is known even when this array element cannot
                    # be interpreted as a test. Keep it in the declaration
                    # denominator; never compact later siblings around it.
                    positions[key].append({**row, "declaration_status": case_record.get("status"),
                                           "declaration_error": case_record.get("failure_category")})
                else:
                    positions[key].append(row)
    else:
        # Retain legacy input compatibility; the extractor ledger is preferred.
        for row in discovery.get("cases", []) if isinstance(discovery, dict) else []:
            key = identity(row)
            if key is not None:
                positions[key].append(row)
        unresolved.extend(discovery.get("files", []) if isinstance(discovery, dict) else [])
    out = []
    consumed = set()
    for key, source_rows in positions.items():
        for source in source_rows:
            out.append({"identity": {"category": key[0], "path": key[1], "ordinal": key[2]},
                        "source": source, "outcomes": [],
                        "status": ("unresolved_source" if source.get("declaration_status") not in (None, "discovered") else "missing")})
    # Keep every discovery position. A repeated identity is ambiguous and
    # must not be silently collapsed to whichever source record came last.
    bykey = defaultdict(list)
    for row in out:
        ident = row["identity"]
        bykey[(ident["category"], ident["path"], ident["ordinal"])].append(row)
    duplicate_keys = {key for key, rows in bykey.items() if len(rows) > 1}
    for key in duplicate_keys:
        for row in bykey[key]:
            row["status"] = "duplicate_source"
    for side in outcomes:
        key = identity(side)
        targets = bykey.get(key, []) if key else []
        if len(targets) != 1 or key in duplicate_keys:
            out.append({"identity": None, "source": None, "outcomes": [side], "status": "orphan"})
            continue
        target = targets[0]
        target["outcomes"].append(side)
        if target.get("status") == "unresolved_source":
            # Preserve the producer record without treating an unrecognized
            # array element as an executable assertion.
            continue
        if key in consumed:
            target["status"] = "duplicate"
            continue
        consumed.add(key)
        source = target["source"]
        source_digest = source.get("source_sha256") or source.get("sha256")
        side_digest = side.get("source_sha256")
        side_id = side.get("id")
        if key[0] != "operators" and side_digest is None and isinstance(side_id, str) and side_id and side_id in bindings:
            # Binding explicitly names the source, but source digest still must be
            # supplied to prove bytes; path binding alone is not digest evidence.
            bound_path = bindings[side.get("id")]
            if isinstance(bound_path, str) and bound_path == key[1]:
                side_digest = source_digest
        base_valid = (isinstance(source_digest, str) and
                 side_digest == source_digest and
                 "adapter_error" in side and side["adapter_error"] is None and
                 isinstance(side.get("conversion_evidence"), str) and
                 bool(side["conversion_evidence"]) and
                 isinstance(side.get("effective_input"), str) and
                 bool(side["effective_input"]) and
                 side["conversion_evidence"] == side["effective_input"])
        if key[0] == "transformations":
            measured_valid = False
            try:
                def strict_hex(value):
                    if not isinstance(value, str) or len(value) % 2 or re.fullmatch(r"[0-9a-fA-F]*", value) is None:
                        return None
                    return bytes.fromhex(value)
                input_bytes = strict_hex(side.get("input_hex"))
                actual_bytes = strict_hex(side.get("actual_output_hex"))
                expected_state = side.get("expected_output_state")
                expected_raw = side.get("expected_output_raw")
                source_case = source.get("case") or {}
                source_input_bytes = _upstream_bytes(source_case.get("input"))
                source_expected_bytes = _upstream_bytes(source_case.get("output")) if "output" in source_case else None
                expected_bytes = strict_hex(side.get("expected_output_hex"))
                input_valid = (input_bytes is not None and source_input_bytes == input_bytes
                               and hashlib.sha256(input_bytes).hexdigest() == side.get("input_sha256")
                               and side.get("id") == f"transformations:{key[1]}#{key[2]}")
                raw_present = "output" in source_case
                if not raw_present:
                    # Replay schema calls an absent assertion `not_asserted`;
                    # older prepared outcomes called the same condition `missing`.
                    expectation_valid = expected_state in ("not_asserted", "missing") and expected_bytes is None and expected_raw is None
                    expected_verdict = "not_asserted"
                elif not isinstance(source_case.get("output"), str):
                    expectation_valid = (expected_state == "invalid_expected_output" and
                                         _typed_json_equal(expected_raw, source_case.get("output")) and expected_bytes is None)
                    expected_verdict = "invalid_expectation"
                elif source_expected_bytes is None:
                    expectation_valid = (expected_state == "indeterminate_expected_output" and
                                         _typed_json_equal(expected_raw, source_case.get("output")) and expected_bytes is None)
                    expected_verdict = "indeterminate_expectation"
                else:
                    expectation_valid = (expected_state == "assertable" and _typed_json_equal(expected_raw, source_case.get("output"))
                                         and expected_bytes is not None and expected_bytes == source_expected_bytes)
                    expected_verdict = None
                measured_valid = (isinstance(source_digest, str) and side_digest == source_digest
                         and side.get("adapter_error") is None and input_valid
                         and side.get("conversion_evidence") == "upstream_json2bin_v1"
                         and actual_bytes is not None)
                # A fixture assertion is optional (or may itself be malformed);
                # it must not suppress independently source-bound actual bytes.
                # Keep assertion validity as its own fact while comparability
                # reflects whether the producer actually measured valid bytes.
                target["measurement_valid"] = measured_valid
                # This field is the fixture's intrinsic assertionability, not
                # whether echoed producer metadata agrees with that fixture.
                # Observation metadata must never promote a missing/malformed
                # source expectation into the declaration denominator.
                target["expected_assertion_valid"] = source_expected_bytes is not None
                producer_assertion_valid = expectation_valid
                if measured_valid and expectation_valid and expected_bytes is not None:
                    producer_assertion_valid = (side.get("actual_equals_expected") is (actual_bytes == expected_bytes)
                                                and side.get("assertion") == ("pass" if actual_bytes == expected_bytes else "fail"))
                elif measured_valid and expectation_valid:
                    producer_assertion_valid = (side.get("actual_equals_expected") is None
                                                and side.get("assertion") == expected_verdict)
                target["producer_assertion_valid"] = producer_assertion_valid
                valid = measured_valid
                # Assertion defects do not erase independently authenticated measured bytes.
                target["measured_output_hex"] = actual_bytes.hex() if measured_valid else None
                target["measured_output_valid"] = measured_valid
            except (KeyError, TypeError, ValueError):
                valid = False
                expected_bytes = actual_bytes = None
            target["actual_output_hex"] = actual_bytes.hex() if measured_valid else None
            # Pair observation equality is separate; never manufacture fixture
            # equality from a producer's echo when the immutable source has no bytes.
            target["actual_equality"] = (actual_bytes == source_expected_bytes) if measured_valid and source_expected_bytes is not None else None
            target["assertion"] = side.get("assertion")
            # The producer's assertion channel is independently attested. A
            # disagreement cannot invalidate captured output bytes, but must
            # not be silently presented as a trustworthy assertion.
            # Distinguish an intrinsically unassertable fixture expectation
            # from a broken byte attestation for a fixture that is assertable.
            # Only the latter makes this row unreliable; neither erases the
            # independently measured bytes or their direct comparison.
            source_expectation_assertable = source_expected_bytes is not None
            if source_expectation_assertable:
                target["producer_assertion_valid"] = (producer_assertion_valid and
                    expected_bytes is not None and
                    side.get("actual_equals_expected") is (actual_bytes == expected_bytes) and
                    side.get("assertion") == ("pass" if actual_bytes == expected_bytes else "fail"))
            if source_expectation_assertable and target["producer_assertion_valid"] is False:
                valid = False
                target["measured_output_hex"] = actual_bytes.hex() if measured_valid else None
                target["measured_output_valid"] = measured_valid
                target["actual_output_hex"] = actual_bytes.hex() if measured_valid else None
        else:
            source_case = source.get("case") or {}
            raw_expected = source_case.get("ret") if isinstance(source_case, dict) else None
            try:
                # Match the replay producer's documented unit_test.cc byte conversions.
                def upstream(value):
                    if not isinstance(value, str): return None
                    def sub(match, width):
                        digits = re.match(r"[0-9a-fA-F]+", match.group(1))
                        if digits is None:
                            return match.group(0)
                        byte = int(digits.group(0)[:width], 16) & 0xff
                        return chr(byte) if byte < 0x80 else chr(0xDC00 + byte)
                    if any(re.match(r"[0-9a-fA-F]+", m.group(1)) is None
                           for m in re.finditer(r"\\[xu]([a-z0-9A-Z]{2}|[a-z0-9A-Z]{4})", value)):
                        return None
                    value = re.sub(r"\\x([a-z0-9A-Z]{2})", lambda m: sub(m, 2), value)
                    value = re.sub(r"\\u([a-z0-9A-Z]{4})", lambda m: sub(m, 4), value)
                    return value.encode("utf-8", "surrogateescape").hex()
                conversion = side.get("conversion_evidence")
                cstr_conversion = conversion == "unit_test_upstream_input_cstr_v2+utf8_param_cstr_v2"
                raw_input = source_case.get("input", "")
                raw_param = source_case.get("param", "")
                # v2 binds YAJL_GET_STRING's C-string construction before
                # json2bin(input). Escape-produced NUL bytes are not truncated.
                # Preserve v1 interpretation for historical producer receipts.
                if cstr_conversion:
                    raw_input = raw_input.split("\0", 1)[0] if isinstance(raw_input, str) else raw_input
                    raw_param = raw_param.split("\0", 1)[0] if isinstance(raw_param, str) else raw_param
                source_input_bytes = _upstream_bytes(raw_input)
                source_input = source_input_bytes.hex() if source_input_bytes is not None else None
                source_param = raw_param.encode("utf-8").hex() if isinstance(raw_param, str) else None
                expected = bool(raw_expected) if type(raw_expected) is int and raw_expected in (0, 1) else None
                operator_id = f"operators:{key[1]}#{key[2]}"
                conversions_match = (source_input is not None and
                                     side.get("effective_input_hex") == source_input and
                                     side.get("effective_input_sha256") == hashlib.sha256(source_input_bytes).hexdigest() and
                                     side.get("effective_param_hex") == source_param and
                                     conversion in ("unit_test_upstream_input_v1+utf8_param_v1",
                                                    "unit_test_upstream_input_cstr_v2+utf8_param_cstr_v2"))
                # A missing/invalid fixture expectation must not erase a valid
                # producer observation. Keep measurement trust, fixture agreement,
                # and producer assertion as distinct facts.
                measurement_valid = (key[0] == "operators" and source_digest == side_digest and
                         side.get("id") == operator_id and conversions_match and
                         type(side.get("observation")) is bool and "adapter_error" in side and side["adapter_error"] is None)
                expected_valid = (expected is not None and type(side.get("expected_raw")) is int
                                  and side.get("expected_raw") == raw_expected and side.get("expected") is expected)
                target["measurement_valid"] = measurement_valid
                # Fixture assertability is a property of the immutable declaration,
                # not whether this producer supplied a matching expectation.
                target["expected_assertion_valid"] = expected is not None
                target["producer_expectation_valid"] = expected_valid
                producer_agrees = side.get("assertion") == ("pass" if side.get("observation") == expected else "fail") if expected_valid else None
                valid = measurement_valid
                target["operator_comparison"] = {
                    "fixture_expected": expected, "replay_expected": side.get("expected"),
                    "fixture_assertion": source_case.get("ret"), "replay_assertion": side.get("assertion"),
                    "observation": side.get("observation"),
                    "assertion_consistent_with_observation": producer_agrees,
                    "observation_agrees_with_fixture": (side.get("observation") == expected) if expected_valid else None,
                    "measurement_valid": measurement_valid,
                    "expectation_status": "assertable" if expected_valid else ("missing" if raw_expected is None else "invalid"),
                    "valid": valid}
            except (TypeError, UnicodeError):
                valid = False
        target["status"] = "comparable" if valid else "unreliable"
    for file_record in unresolved:
        status = file_record.get("status") if isinstance(file_record, dict) else None
        if status != "ok" or (isinstance(file_record, dict) and file_record.get("failure_category")):
            out.append({"identity": None, "source": file_record, "outcomes": [],
                        "status": "unresolved_source"})
    # The projection is a retained report, not a view into caller-owned JSON.
    # Detach recursively so later edits to nested declaration/producer records
    # cannot rewrite provenance or original expectations after construction.
    return copy.deepcopy(out)


def declaration_view(discovery, outcomes=(), bindings=None):
    """Reusable ordinal-preserving declarations and validity denominators."""
    rows = project(discovery, outcomes, bindings)
    declared = [row for row in rows if row.get("identity") is not None]
    def expectation_valid(row):
        if "expected_assertion_valid" in row:
            return bool(row["expected_assertion_valid"])
        source = row.get("source") or {}
        case = source.get("case") or {}
        if row["identity"]["category"] == "operators":
            value = case.get("ret")
            return type(value) is int and value in (0, 1)
        if row["identity"]["category"] == "transformations":
            return "output" in case and _upstream_bytes(case.get("output")) is not None
        return False
    return {"rows": rows, "denominators": {
        "declared_positions": len(declared),
        "measurement_valid": sum(row.get("measurement_valid", False)
                                  for row in declared),
        "expected_assertion_valid": sum(expectation_valid(row) for row in declared),
        "unresolved_files": sum(row.get("status") == "unresolved_source" for row in rows)}}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("discovery", type=Path, help="discovery ledger JSON")
    parser.add_argument("outcomes", nargs="+", type=Path, help="prepared JSONL outcomes")
    parser.add_argument("--bindings", type=Path, help="explicit outcome-id to source-path JSON")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    discovery = json.loads(args.discovery.read_text(encoding="utf-8"))
    rows = [row for path in args.outcomes for row in load_jsonl(path)]
    bindings = json.loads(args.bindings.read_text(encoding="utf-8")) if args.bindings else {}
    result = {"projection": "unit-outcome-correspondence-v1",
              "discovery_sha256": hashlib.sha256(args.discovery.read_bytes()).hexdigest(),
              "rows": project(discovery, rows, bindings)}
    args.output.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
