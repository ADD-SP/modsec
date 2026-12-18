#!/usr/bin/env python3
"""Encode supported request fields for the offline Rust Engine stage bridge."""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
import os
import subprocess
from pathlib import Path



def _unknown_paths(value: object, prefix: str) -> list[str]:
    """Return nested input keys the stage bridge does not interpret."""
    known = {"method", "uri", "version", "headers", "data", "body", "response_status",
             "response_headers", "response_body", "data_bytes"}
    found: list[str] = []
    if isinstance(value, dict):
        for key, child in value.items():
            path = f"{prefix}.{key}" if prefix else str(key)
            if (prefix == "" and key not in known) or prefix:
                found.append(path)
            found.extend(_unknown_paths(child, path))
    return found


def stage_expectations(case: object, fixture_path: str = "", fixture_sha256: str = "",
                       test_ordinal: int = 0) -> list[dict[str, object]]:
    """Keep decoded predicates, identity and support assessment separate from verdicts."""
    stages = case.stages
    result = []
    for stage in stages:
        predicates = stage.predictions
        predicate_states = _predicate_states(predicates)
        result.append({
            "identity": {"path": fixture_path, "ordinal": test_ordinal,
                         "sha256": fixture_sha256, "stage_ordinal": stage.index},
            "source": stage.source, "rule_id": stage.rule_id, "test_id": stage.test_id,
            "stage_index": stage.index, "input": dict(stage.input),
            "expectation_present": stage.predictions_present,
            "expectation": predicates,
            "predicate_states": predicate_states,
            "assertion_status": "missing" if not stage.predictions_present else "not_evaluated",
        })
    return result


def _predicate_states(value: object, path: str = "output") -> list[dict[str, str]]:
    """Classify predicates the bridge understands without claiming any verdict."""
    if not isinstance(value, dict):
        return [{"path": path, "state": "invalid"}]
    states: list[dict[str, str]] = []

    def classify(key: str, child: object, child_path: str, *, recognized: bool) -> None:
        if not recognized:
            if isinstance(child, dict) and child:
                for nested_key, nested in child.items():
                    classify(str(nested_key), nested, f"{child_path}.{nested_key}", recognized=False)
            else:
                states.append({"path": child_path, "state": "unknown"})
        elif key == "status":
            state = "supported" if isinstance(child, int) and not isinstance(child, bool) else "invalid"
            states.append({"path": child_path, "state": state})
        elif key in {"expect_id", "no_expect_id"}:
            state = "supported" if isinstance(child, int) and not isinstance(child, bool) else "invalid"
            states.append({"path": child_path, "state": state})
        elif key in {"expect_ids", "no_expect_ids"}:
            valid = (isinstance(child, list) and
                     all(isinstance(item, int) and not isinstance(item, bool) for item in child))
            states.append({"path": child_path, "state": "supported" if valid else "invalid"})
        elif isinstance(child, dict):
            if not child:
                states.append({"path": child_path, "state": "unknown"})
            else:
                for nested_key, nested in child.items():
                    classify(str(nested_key), nested, f"{child_path}.{nested_key}", recognized=False)
        else:
            states.append({"path": child_path, "state": "unknown"})

    for key, child in value.items():
        child_path = f"{path}.{key}"
        if path != "output":
            classify(str(key), child, child_path, recognized=False)
        elif key == "status":
            classify(str(key), child, child_path, recognized=True)
        elif key == "log" and not isinstance(child, dict):
            states.append({"path": child_path, "state": "invalid"})
        elif key == "log":
            for nested_key, nested in child.items():
                classify(str(nested_key), nested, f"{child_path}.{nested_key}",
                         recognized=nested_key in {"expect_id", "expect_ids", "no_expect_id", "no_expect_ids"})
        else:
            classify(str(key), child, child_path, recognized=False)
    return states


def stage_predicate_dispositions(expectation: object, present: bool, assessment: dict[str, object],
                                 stage_index: int) -> list[dict[str, object]]:
    """Return per-element verdict records, never deriving host values from Rust outcomes.

    Log ID predicates use the final ordered stage-local stored-message field emitted
    by the producer's LOGGING observation. Callback data is intentionally ignored.
    """
    states = _predicate_states(expectation)
    complete = assessment.get("complete") is True
    records: list[dict[str, object]] = []
    for item in states:
        path, state = item["path"], item["state"]
        predicate = path.rsplit(".", 1)[-1]
        value: object = expectation
        for component in path.split(".")[1:]:
            value = value[component] if isinstance(value, dict) and component in value else None
        values = value if predicate.endswith("_ids") and isinstance(value, list) else [value]
        if predicate.endswith("_ids") and value == [] and state == "supported":
            records.append({"stage_index": stage_index, "path": path, "element_index": None,
                            "expected": value, "disposition": "passed",
                            "reason": "empty ID list is ignored by go-ftw"})
            continue
        if predicate.endswith("_ids") and isinstance(value, list) and value and state == "supported":
            actual = assessment.get("stored_log_ids", {}).get(stage_index)
            positive = predicate == "expect_ids"
            # go-ftw's plural predicates describe the whole list: every
            # positive ID must be present and no forbidden ID may be present.
            # Keep membership evidence per element and expose the original
            # predicate result separately; per-element rows are not the
            # aggregate assertion.
            all_matched = (isinstance(actual, list) and
                           all(expected in actual for expected in value))
            aggregate_passed = all_matched if positive else not any(expected in actual for expected in value) if isinstance(actual, list) else False
            for ordinal, expected in enumerate(value):
                if complete and isinstance(actual, list):
                    matched = expected in actual
                    element_passed = matched if positive else not matched
                    disposition = "passed" if element_passed else "failed"
                    reason = ("ID present in stage-local stored rule records" if matched
                              else "ID absent from stage-local stored rule records")
                    aggregate_disposition = "passed" if aggregate_passed else "failed"
                else:
                    disposition = "incomplete" if not complete else "unsupported"
                    reason = "stage transcript is not complete" if not complete else "stored rule channel unavailable"
                    aggregate_disposition = disposition
                records.append({"stage_index": stage_index, "path": path, "element_index": ordinal,
                                "expected": expected, "disposition": disposition,
                                "aggregate_disposition": aggregate_disposition, "reason": reason})
            continue
        for ordinal, expected in enumerate(values):
            if state == "invalid":
                disposition, reason = "malformed", "predicate value has invalid type"
            elif state == "unknown":
                disposition, reason = "unknown", "unsupported output predicate"
            elif not complete:
                disposition, reason = "incomplete", "stage transcript is not complete"
            elif predicate != "status" and stage_index in assessment.get("stored_log_ids", {}):
                actual = assessment["stored_log_ids"][stage_index]
                wanted = expected if isinstance(expected, int) else None
                positive = predicate in {"expect_id", "expect_ids"}
                matched = wanted in actual
                passed = matched if positive else not matched
                disposition = "passed" if passed else "failed"
                reason = "matched stage-local stored rule record" if matched else "ID absent from stage-local stored rule records"
            else:
                disposition = "unsupported"
                reason = "no trusted host status observation" if predicate == "status" else "stored rule channel unavailable"
            records.append({"stage_index": stage_index, "path": path, "element_index": ordinal,
                            "expected": expected, "disposition": disposition, "reason": reason})
    if not present:
        return [{"stage_index": stage_index, "path": "output", "element_index": None,
                 "expected": None, "disposition": "missing", "reason": "output expectation absent"}]
    return records
def invocation_ledger(case: object, output: str, fixture_path: str = "",
                      fixture_sha256: str = "", test_ordinal: int = 0) -> list[dict[str, object]]:
    """Index host phase calls in order; distinguish omitted phases from empty data.

    The bridge's existing STAGE rows remain untouched. This supplementary view
    reports only calls evidenced by those rows; it never invents an engine result.
    """
    observed: dict[tuple[int, str], tuple[str, str]] = {}
    for line in output.splitlines():
        fields = line.split("\t")
        if len(fields) >= 4 and fields[0] == "STAGE":
            try:
                stage_index = int(fields[1])
            except ValueError:
                continue
            phase = fields[2]
            if fields[3] == "error":
                observed[(stage_index, phase)] = ("error", "\t".join(fields[4:]))
            elif (fields[3] == "Continue" or fields[3].startswith("Deny {") or
                  fields[3].startswith("RequestBodyRejected {") or
                  fields[3].startswith("ResponseBodyRejected {")):
                observed[(stage_index, phase)] = ("outcome", fields[3])
            else:
                # Unknown bridge status is malformed observation, not evidence
                # that the phase completed successfully.
                observed[(stage_index, phase)] = ("error", "unrecognized bridge status: " + fields[3])
    ledger: list[dict[str, object]] = []
    for stage in case.stages:
        from adapter import materialize_request, header_string
        values = materialize_request(stage.input)
        candidates = [("HEADERS", True, "host always invokes request headers"),
            ("BODY", bool(values.get("data_bytes", values.get("data", values.get("body", "")))),
             ("host skips request body: body field is absent" if not any(k in values for k in ("data_bytes", "data", "body")) else
              "host skips request body: body bytes are empty") if values.get("data_bytes", values.get("data", values.get("body", ""))) == b"" or values.get("data_bytes", values.get("data", values.get("body", ""))) == ""
             else "host invokes request body only for non-empty bytes"),
                      ("RESPONSE_HEADERS", values.get("response_status") is not None,
                       "response status absent"),
                      ("RESPONSE_BODY", values.get("response_status") is not None and
                       values.get("response_body") is not None, "response status/body absent"),
                      ("LOGGING", True, "host invokes logging")]
        for phase, eligible, reason in candidates:
            row = {"identity": {"path": fixture_path, "ordinal": test_ordinal,
                                "sha256": fixture_sha256, "stage_ordinal": stage.index},
                   "stage_index": stage.index, "call_index": len(ledger), "phase": phase}
            result = observed.get((stage.index, phase))
            if result is not None:
                row.update({"status": result[0], "result": result[1]})
            elif not eligible:
                row.update({"status": "not_called", "reason": reason})
            else:
                # Absence of a bridge row is not evidence the host skipped the
                # call: it may have failed earlier or the bridge output may be
                # incomplete. Keep that distinct from policy-based omission.
                row.update({"status": "unobserved", "reason": "no bridge observation"})
            ledger.append(row)
    return ledger


def assess_stage_output(case: object, raw: bytes, *, ftw_host: bool = False) -> dict[str, object]:
    """Check the bridge transcript against calls the host was eligible to make.

    This is deliberately independent of process exit status. The raw transcript
    is retained by the caller; malformed/truncated records never count as calls.
    """
    problems: list[str] = []
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        text = raw.decode("utf-8", errors="replace")
        problems.append("stdout contains malformed UTF-8")
    if raw and not raw.endswith(b"\n"):
        problems.append("stdout lacks final LF record terminator")
    if b"\r" in raw:
        problems.append("stdout contains CR framing bytes")
    records = text.splitlines()
    actual: list[tuple[str, str, str]] = []
    diagnostics: list[str] = []
    stored_log_ids: dict[int, list[int]] = {}
    stage_observations: dict[tuple[int, str], list[dict[str, object]]] = {}
    transcript_observations: list[dict[str, object]] = []
    audit_decisions: dict[int, list[dict[str, str]]] = {}
    load_records = 0
    for line in records:
        fields = line.split("\t")
        if fields[0] != "STAGE":
            diagnostics.append(line)
            if fields[0] == "LOAD":
                load_records += 1
                if fields != ["LOAD", "ok", "1"]:
                    problems.append("rules load did not report success")
            elif fields[0] == "FRAME" and len(fields) >= 2 and fields[1] == "error":
                problems.append("bridge reported a framing error")
            continue
        if len(fields) < 5:
            problems.append("malformed STAGE record")
            transcript_observations.append({"channel": "rust_process_result", "raw_record": line,
                                            "status": "invalid"})
            continue
        actual.append((fields[1], fields[2], fields[3]))
        try:
            stage_number = int(fields[1])
        except ValueError:
            problems.append("invalid stage identity")
            continue
        observation = {
            "stage_index": stage_number, "phase": fields[2],
            "channel": "rust_process_result", "result": fields[3], "raw_record": line}
        transcript_observations.append(observation)
        stage_observations.setdefault((stage_number, fields[2]), []).append(observation)
        if fields[2] == "LOGGING" and fields[3] != "error":
            audit_values = [v for v in fields[4:-1] if v.startswith("audit=")]
            if len(audit_values) != 1 or audit_values[0] not in {"audit=true", "audit=false", "audit=unavailable"}:
                problems.append("missing, duplicate, or invalid terminal audit decision")
            else:
                audit_decisions.setdefault(stage_number, []).append({
                    "stage_index": stage_number, "channel": "rust_terminal_audit_decision",
                    "result": audit_values[0][6:], "raw_field": audit_values[0]})
        if fields[2] == "LOGGING" and len(fields) >= 6 and fields[3] != "error":
            try:
                # STAGE logging's final field is the producer's retained message
                # IDs, not callback output; empty final field is observed empty.
                stage_id = int(fields[1])
                stored_log_ids[stage_id] = [] if fields[-1] == "" else [int(v) for v in fields[-1].split(",")]
            except ValueError:
                problems.append("malformed stored rule ID channel")
        if fields[3] == "error":
            problems.append("stage call reported an error")
    if load_records != 1:
        problems.append("missing or duplicate LOAD record")
    expected: list[tuple[str, str]] = []
    for stage in case.stages:
        values = stage.input
        expected.append((str(stage.index), "HEADERS"))
        if ftw_host or values.get("data", values.get("body", "")) != "":
            expected.append((str(stage.index), "BODY"))
        if values.get("response_status") is not None:
            expected.append((str(stage.index), "RESPONSE_HEADERS"))
            if values.get("response_body") is not None:
                expected.append((str(stage.index), "RESPONSE_BODY"))
        expected.append((str(stage.index), "LOGGING"))
    observed = [(stage, phase) for stage, phase, _ in actual]
    if len(observed) != len(set(observed)):
        problems.append("duplicate stage/phase record")
    if observed != expected:
        problems.append("stage records missing, unknown, or out of lifecycle order")
    allowed = {"Continue", "Deny {", "RequestBodyRejected {", "ResponseBodyRejected {", "error"}
    for _, _, status in actual:
        if status not in allowed and not any(status.startswith(item) for item in allowed if item.endswith("{")):
            problems.append("unknown stage status")
            break
    ordered_outcomes = []
    for observation in transcript_observations:
        row = dict(observation)
        if row.get("phase") == "LOGGING":
            row["audit_decisions"] = audit_decisions.get(row.get("stage_index"), [])
        ordered_outcomes.append(row)
    stage_records = []
    for stage in case.stages:
        logging_seen = any(number == str(stage.index) and phase == "LOGGING"
                           for number, phase, _ in actual)
        stage_records.append({"logging_completed": logging_seen and stage.index in stored_log_ids,
                              "stage_boundary": not problems,
                              "stored_channel_observed": stage.index in stored_log_ids,
                              "actual_ordered_ids": stored_log_ids.get(stage.index),
                              "ordered_phase_outcomes": [row for row in ordered_outcomes if row["stage_index"] == stage.index]})
    return {"complete": not problems, "problems": problems, "stored_log_ids": stored_log_ids,
            "stage_records": stage_records, "ordered_phase_outcomes": ordered_outcomes,
            "raw_output": raw.decode("utf-8", errors="replace"),
            "expected_stage_records": len(expected), "observed_stage_records": len(actual),
            "diagnostic_records": diagnostics}


def validate_source_receipt(stderr: bytes, expected: list[tuple[bytes, bytes, list[bytes], bytes]]) -> dict[str, object]:
    """Validate measured ordered source requests, resolutions, ancestry and bytes."""
    problems: list[str] = []
    try:
        lines = stderr.decode("utf-8").splitlines()
    except UnicodeDecodeError:
        lines = stderr.decode("utf-8", errors="replace").splitlines()
        problems.append("receipt stderr is not UTF-8")
    seen = [line for line in lines if line.startswith("SOURCE\t")]
    parsed = []
    for line in seen:
        fields = line.split("\t")
        try:
            if len(fields) != 7:
                raise ValueError()
            ancestry = [bytes.fromhex(item) for item in fields[4].split(",")] if fields[4] else []
            parsed.append((int(fields[1]), bytes.fromhex(fields[2]), bytes.fromhex(fields[3]),
                           ancestry, int(fields[5]), int(fields[6], 16)))
        except ValueError:
            problems.append("malformed SOURCE receipt")
    if len(parsed) != len(expected):
        problems.append("source receipt count does not match expected reads")
    for index, (requested, resolved, ancestry, content) in enumerate(expected):
        h = 0xcbf29ce484222325
        for byte in content:
            h = ((h ^ byte) * 0x100000001b3) & 0xffffffffffffffff
        if index >= len(parsed) or parsed[index] != (index, requested, resolved, ancestry, len(content), h):
            problems.append(f"source receipt mismatch at ordered read {index}")
    serializable_reads = [{"index": index, "requested_path_hex": requested.hex(),
                           "resolved_path_hex": resolved.hex(),
                           "ancestry_path_hex": [path.hex() for path in ancestry],
                           "byte_length": length, "fnv64": f"{digest:016x}"}
                          for index, requested, resolved, ancestry, length, digest in parsed]
    return {"complete": not problems, "problems": problems,
            "raw_receipt": stderr.decode("utf-8", errors="replace"),
            "reads": serializable_reads}


def _fruit_profile_inputs(root: Path) -> list[tuple[bytes, bytes, list[bytes], bytes]]:
    """Bind the local KAT to its external source-only manifest and load order."""
    manifest = json.loads(Path(__file__).with_name("fruit-loader-manifest.json").read_text(encoding="utf-8"))
    expected_bytes = {name: value.encode("utf-8") for name, value in manifest["sources"].items()}
    if list(expected_bytes)[1:] != manifest["include_order"] or manifest["root"] != "main.conf":
        raise ValueError("synthetic loader manifest order/root is inconsistent")
    result = []
    main = (root / "main.conf").resolve(strict=True)
    for name, contents in expected_bytes.items():
        path = (root / name).resolve(strict=True)
        requested = main if name == "main.conf" else main.parent / name
        ancestry = [] if name == "main.conf" else [main]
        result.append((os.fsencode(requested), os.fsencode(path),
                       [os.fsencode(parent) for parent in ancestry], contents))
    return result


def encode(rules: bytes, fixture: Path, test_id: str, ordinal: int | None = None) -> tuple[bytes, list[str]]:
    # Keep YAML optional for callers that consume an already parsed inventory.
    from adapter import parse_fixture

    cases = parse_fixture(fixture.read_bytes(), fixture.name)
    matches = [item for item in cases if str(item.test_id) == test_id]
    if not matches:
        raise ValueError(f"test_id {test_id!r} not found")
    if ordinal is not None:
        if ordinal < 0 or ordinal >= len(cases) or str(cases[ordinal].test_id) != test_id:
            raise ValueError(f"test_id {test_id!r} does not match ordinal {ordinal}")
        matches = [cases[ordinal]]
    if len(matches) != 1:
        raise ValueError(f"test_id {test_id!r} is ambiguous ({len(matches)} cases)")
    return encode_stage_records(rules, matches[0])


def encode_stage_records(rules: bytes, case: object) -> tuple[bytes, list[str]]:
    """Encode a pre-parsed case, without re-reading or reparsing source YAML."""
    from adapter import materialize_request, header_string
    if not case.stages:
        raise ValueError("fixture has no stages")
    lines = ["RULES\t" + rules.hex()]
    unsupported: list[str] = []
    for index, stage in enumerate(case.stages):
        if stage.index != index:
            raise ValueError("malformed stage ordering")
        values = materialize_request(stage.input)
        unsupported.extend(f"stage_{index}:input.{path}" for path in _unknown_paths(values, "")
                           if path not in values)
        method = values["method"]
        if not isinstance(method, str):
            raise ValueError(f"stage {index}: method is not text")
        allowed = {"method", "uri", "version", "headers", "data", "body", "data_bytes", "encoded_request", "response_status", "response_headers", "response_body"}
        unsupported.extend(f"stage_{index}:{field}" for field in sorted(set(values) - allowed))
        uri = values.get("uri", "")
        version = values.get("version", "")
        if not isinstance(uri, str) or not isinstance(version, str):
            raise ValueError(f"stage {index}: uri and version must be text")
        lines.append(f"STAGE\t{index}\t{method.encode().hex()}\t{uri.encode().hex()}\t{version.encode().hex()}")
        headers = values.get("headers", [])
        if isinstance(headers, dict):
            pairs = list(headers.items())
        elif isinstance(headers, list):
            pairs = headers
        else:
            raise ValueError(f"stage {index}: headers must be a mapping or ordered pair list")
        for pair in pairs:
            if isinstance(pair, dict) and set(pair) == {"name", "value"}:
                name, value = pair["name"], pair["value"]
            elif isinstance(pair, (list, tuple)) and len(pair) == 2:
                name, value = pair
            else:
                raise ValueError(f"stage {index}: malformed header pair")
            if not isinstance(name, str):
                raise ValueError(f"stage {index}: header name must be text")
            if isinstance(value, bytes):
                value_bytes = value
            else:
                value_bytes = header_string(value).encode()
            lines.append(f"HEADER\t{index}\t{name.encode().hex()}\t{value_bytes.hex()}")
        if "data" in values and "body" in values:
            raise ValueError(f"stage {index}: both data and body supplied")
        body_field = "data_bytes" if "data_bytes" in values else "data" if "data" in values else "body" if "body" in values else None
        if body_field is not None:
            body = values[body_field]
            if isinstance(body, bytes):
                body_bytes = body
            elif isinstance(body, str):
                body_bytes = body.encode()
            else:
                raise ValueError(f"stage {index}: {body_field} must be bytes or text")
            lines.append(f"BODY\t{index}\t{body_bytes.hex()}")
        response_status = values.get("response_status")
        response_headers = values.get("response_headers", [])
        response_body = values.get("response_body")
        if response_status is not None:
            if isinstance(response_status, bool) or not isinstance(response_status, int) or not 100 <= response_status <= 599:
                raise ValueError(f"stage {index}: response_status must be an integer from 100 to 599")
            lines.append(f"RESPONSE_STATUS\t{index}\t{response_status}")
        if response_body is not None and response_status is None:
            # Keep the input represented in the adapter, but this bridge cannot
            # invoke response processing without a host status.
            unsupported.append(f"stage_{index}:response_body")
        if isinstance(response_headers, dict):
            response_headers = list(response_headers.items())
        if not isinstance(response_headers, list):
            raise ValueError(f"stage {index}: response_headers must be a mapping or ordered pair list")
        for pair in response_headers:
            if isinstance(pair, dict) and set(pair) == {"name", "value"}:
                name, value = pair["name"], pair["value"]
            elif isinstance(pair, (list, tuple)) and len(pair) == 2:
                name, value = pair
            else:
                raise ValueError(f"stage {index}: malformed response header pair")
            if not isinstance(name, str) or not isinstance(value, str):
                raise ValueError(f"stage {index}: response header names and values must be text")
            if response_status is None:
                unsupported.append(f"stage_{index}:response_headers")
            else:
                lines.append(f"RESPONSE_HEADER\t{index}\t{name.encode().hex()}\t{value.encode().hex()}")
        if response_body is not None and response_status is not None:
            if not isinstance(response_body, str):
                raise ValueError(f"stage {index}: response_body must be text")
            lines.append(f"RESPONSE_BODY\t{index}\t{response_body.encode().hex()}")
        predictions = stage.predictions or {}
        if predictions:
            unsupported.append(f"stage_{index}:assertions_not_evaluated")
    return ("\n".join(lines) + "\n").encode("ascii"), unsupported


def main() -> None:
    from adapter import parse_fixture
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("rules", type=Path)
    parser.add_argument("test_id")
    parser.add_argument("--ordinal", type=int, help="disambiguate duplicate labels using fixture order")
    parser.add_argument("--runner", required=True, type=Path, help="built modsec-unit-replay executable")
    parser.add_argument("--file-profile-root", type=Path,
                        help="opt in to the fixed local fruit profile (main.conf includes a.conf then b.conf)")
    args = parser.parse_args()
    fixture_bytes = args.fixture.read_bytes()
    rules_bytes = args.rules.read_bytes()
    wire, unsupported = encode(rules_bytes, args.fixture, args.test_id, args.ordinal)
    command = [str(args.runner), "--stage"]
    expected_reads = None
    if args.file_profile_root is not None:
        expected_reads = _fruit_profile_inputs(args.file_profile_root)
        # The producer is given only the known synthetic profile root; identity
        # is established from its SOURCE receipt, never from the argument alone.
        command = [str(args.runner), "--stage", "--file-evidence",
                   str((args.file_profile_root / "main.conf").resolve())]
        command.append("--load-receipts-v1")
        wire = b"".join(line for line in wire.splitlines(keepends=True)
                        if not line.startswith(b"RULES\t"))
    result = subprocess.run(command, input=wire, capture_output=True, check=False)
    cases = parse_fixture(fixture_bytes, args.fixture.as_posix())
    selected_ordinal = args.ordinal if args.ordinal is not None else next(
        index for index, case in enumerate(cases) if str(case.test_id) == args.test_id)
    selected_case = cases[selected_ordinal]
    fixture_hash = hashlib.sha256(fixture_bytes).hexdigest()
    output = result.stdout.decode("utf-8", errors="replace")
    assessment = assess_stage_output(selected_case, result.stdout)
    receipt = None
    if expected_reads is not None:
        receipt = validate_source_receipt(result.stdout, expected_reads)
        if not receipt["complete"]:
            assessment["complete"] = False
            assessment["problems"].extend(receipt["problems"])
    if result.returncode != 0:
        assessment["complete"] = False
        assessment["problems"].append("runner exited nonzero")
    prepared = stage_expectations(selected_case, args.fixture.as_posix(), fixture_hash, selected_ordinal)
    for stage, record in zip(selected_case.stages, prepared):
        record["predicate_dispositions"] = stage_predicate_dispositions(
            stage.predictions, stage.predictions_present, assessment, stage.index)
    report = {"test_id": args.test_id, "fixture": args.fixture.as_posix(),
              "fixture_sha256": fixture_hash,
              "identity": {"path": args.fixture.as_posix(), "ordinal": selected_ordinal,
                           "sha256": fixture_hash},
              "rules_bytes": len(rules_bytes), "rules_sha256": hashlib.sha256(rules_bytes).hexdigest(),
              "stage_output": output,
              "stage_output_raw_base64": base64.b64encode(result.stdout).decode("ascii"),
              "stage_output_assessment": assessment,
              "invocation_ledger": invocation_ledger(selected_case, output, args.fixture.as_posix(), fixture_hash, selected_ordinal),
              "stderr": result.stderr.decode("utf-8", errors="replace"),
              "source_receipt": receipt,
              "returncode": result.returncode, "unsupported_or_unobserved": unsupported,
              "prepared_stages": prepared}
    print(json.dumps(report, indent=2))
    if result.returncode or (receipt is not None and not receipt["complete"]):
        raise SystemExit(result.returncode or 2)


if __name__ == "__main__":
    main()
