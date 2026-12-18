#!/usr/bin/env python3
"""Replay one explicitly selected FTW case through the local native adapter.

Method, URI and ordered request headers are mapped to the public transaction
API. Other fixture fields/predicates are surfaced as unsupported.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import struct
import hashlib
from pathlib import Path

from adapter import evaluate_log_ids, evaluate_status, parse_fixture


def parse_native_transaction_associations(output: str, expected_stages: int) -> dict:
    """Bind native engine-state observations to the transaction IDs in raw output.

    Positional stage labels alone are not proof of association: BIND must name
    the same transaction as TX and repeat the actual ENGINE_STATE observation.
    """
    stages = {}
    problems = []
    for number in range(1, expected_stages + 1):
        stages[number] = {"stage": number, "status": "missing", "transaction_id": None, "load_instance": None,
                          "engine_state": None, "binding": None}
    for line in output.splitlines():
        p = line.split("\t")
        if not p or p[0] not in ("TX", "ENGINE_STATE", "BIND"):
            continue
        try:
            n = int(p[1])
            if n not in stages:
                raise ValueError("stage out of range")
            row = stages[n]
            if p[0] == "TX":
                if len(p) != 6 or p[2] != "native.m_id" or not p[3]:
                    raise ValueError("malformed TX")
                if row["transaction_id"] is not None: raise ValueError("duplicate TX")
                row["transaction_id"] = p[3]
                row["load_instance"] = p[5]
            elif p[0] == "ENGINE_STATE":
                if len(p) != 6 or p[2:4] != ["initial", "native.getRuleEngineState"]:
                    raise ValueError("malformed ENGINE_STATE")
                if row["engine_state"] is not None: raise ValueError("duplicate ENGINE_STATE")
                row["engine_state"] = {"value": p[4], "name": p[5]}
            else:
                if len(p) != 7 or p[2:4] != ["initial", "native.getRuleEngineState"]:
                    raise ValueError("malformed BIND")
                if row["binding"] is not None: raise ValueError("duplicate BIND")
                row["binding"] = {"transaction_id": p[4], "value": p[5], "name": p[6]}
        except (ValueError, IndexError) as exc:
            problems.append(f"{line}: {exc}")
    for n, row in stages.items():
        tx, state, bind = row["transaction_id"], row["engine_state"], row["binding"]
        if tx is None or state is None or bind is None:
            row["status"] = "missing"
        elif bind["transaction_id"] != tx or (bind["value"], bind["name"]) != (state["value"], state["name"]):
            row["status"] = "crosswired"
        else:
            row["status"] = "observed"
    return {"stages": list(stages.values()), "problems": problems,
            "status": "observed" if all(r["status"] == "observed" for r in stages.values()) and not problems else "invalid"}

def api_version_for_evidence(token: str) -> str:
    import re
    match = re.fullmatch(r"HTTP/([0-9]+\.[0-9]+)", token)
    if match: return match.group(1)
    if re.fullmatch(r"[0-9]+\.[0-9]+", token): return token
    raise ValueError("invalid HTTP version token")


def replay(fixture: Path, rules: Path, runner: Path, test_id: str, ordinal: int | None = None,
           root: Path | None = None, file_profile_root: Path | None = None) -> dict:
    # Capture once: parsing and evidence identity must describe the same bytes.
    source_bytes = fixture.read_bytes()
    try:
        source_path = fixture.resolve(strict=True)
        # Without a caller-provided evidence root, anchor identities at the
        # filesystem root rather than the fixture's parent (which erases the
        # directory component and collides for duplicate basenames).
        source_root = (root if root is not None else Path("/")).resolve(strict=True)
        source_identity = source_path.relative_to(source_root).as_posix()
    except (OSError, ValueError) as exc:
        raise ValueError(f"fixture must be an existing file beneath the current working directory: {fixture}") from exc
    if not source_path.is_file():
        raise ValueError(f"fixture is not a regular file: {fixture}")
    cases = parse_fixture(source_bytes, source_identity)
    matches = [(index, case) for index, case in enumerate(cases) if str(case.test_id) == test_id]
    if not matches:
        raise ValueError(f"test_id {test_id!r} not found in {fixture}")
    if ordinal is None:
        if len(matches) != 1:
            raise ValueError(f"test_id {test_id!r} is ambiguous; supply --ordinal (0-based fixture order)")
        selected_ordinal, case = matches[0]
    else:
        if isinstance(ordinal, bool) or ordinal < 0 or ordinal >= len(cases):
            raise ValueError(f"ordinal {ordinal!r} is outside fixture test range")
        if str(cases[ordinal].test_id) != test_id:
            raise ValueError(f"test_id {test_id!r} does not match ordinal {ordinal}")
        selected_ordinal, case = ordinal, cases[ordinal]
    if not case.stages:
        raise ValueError("replay requires at least one stage")
    if any(stage.index != index for index, stage in enumerate(case.stages)):
        raise ValueError("malformed stage ordering")
    stage = case.stages[0]
    fields = stage.input
    required = {"method", "uri"}
    for item in case.stages:
        missing = sorted(required - set(item.input))
        if missing:
            raise ValueError(f"stage {item.index}: cannot replay with absent required API inputs: {', '.join(missing)}")
        values = item.input
        if any(key in values for key in ("response_body", "response_data")) and "response_status" not in values:
            raise ValueError(f"stage {item.index}: response body without response_status cannot be represented by this API")
    headers = fields.get("headers", {})
    if not isinstance(headers, dict) or not all(isinstance(k, str) and isinstance(v, str) for k, v in headers.items()):
        raise ValueError("request headers must be a string-to-string mapping")
    body = fields.get("data", fields.get("body", ""))
    if not isinstance(body, str):
        raise ValueError("request body must be decoded text")
    unsupported_fields = sorted(set(fields) - {"method", "uri", "version", "headers", "data", "body", "dest_addr", "port"})
    expected_ids = []
    unexpected_ids = []
    pred = stage.predictions or {}
    if isinstance(pred, dict) and isinstance(pred.get("log"), dict):
        log = pred["log"]
        for key in ("expect_ids", "expect_id", "no_expect_ids", "no_expect_id"):
            if key in log:
                values = log[key] if isinstance(log[key], list) else [log[key]]
                target = unexpected_ids if key.startswith("no_") else expected_ids
                target.extend(int(value) for value in values)
    method = fields["method"]
    uri = fields["uri"]
    if not isinstance(method, str) or not isinstance(uri, str):
        raise ValueError("method and uri must be text")
    version = fields.get("version", "1.1")
    # processConnection requires connection metadata; these are explicit adapter
    # defaults when FTW omits them, not request fields or network destinations.
    dest_addr = fields.get("dest_addr", "127.0.0.1")
    port = fields.get("port", 80)
    if not all(isinstance(value, str) for value in (version, dest_addr)):
        raise ValueError("version and dest_addr must be text")
    api_version_for_evidence(version)
    if isinstance(port, bool) or not isinstance(port, (int, str)) or (isinstance(port, str) and not port.isdecimal()):
        raise ValueError("port must be an integer or decimal text")
    port_number = int(port)
    if not 0 <= port_number <= 65535:
        raise ValueError("port must be between 0 and 65535")
    def field(value: bytes) -> bytes:
        return struct.pack(">I", len(value)) + value
    response_status = fields.get("response_status")
    response_body = fields.get("response_body", fields.get("response_data", ""))
    if response_status is not None and not isinstance(response_status, str):
        raise ValueError("response_status must be text")
    if not isinstance(response_body, str):
        raise ValueError("response body must be decoded text")
    response_code = 200
    if response_status:
        try:
            response_code = int(response_status.split(None, 1)[0])
        except (ValueError, IndexError) as exc:
            raise ValueError("response_status must begin with an HTTP status code") from exc
        if not 100 <= response_code <= 599:
            raise ValueError("response_status code must be between 100 and 599")
    response_supplied = response_status is not None or "response_body" in fields or "response_data" in fields
    def encode_stage(current):
        values = current.input
        h = values.get("headers", {})
        if not isinstance(h, dict) or not all(isinstance(k, str) and isinstance(v, str) for k, v in h.items()):
            raise ValueError("request headers must be a string-to-string mapping")
        b = values.get("data", values.get("body", ""))
        if not isinstance(b, str): raise ValueError("request body must be decoded text")
        m, u = values["method"], values["uri"]
        v, d, pnum = values.get("version", "1.1"), values.get("dest_addr", "127.0.0.1"), values.get("port", 80)
        if not all(isinstance(x, str) for x in (m, u, v, d)): raise ValueError("method, uri, version and dest_addr must be text")
        api_version_for_evidence(v)
        if isinstance(pnum, bool) or not isinstance(pnum, (int, str)) or (isinstance(pnum, str) and not pnum.isdecimal()): raise ValueError("port must be an integer or decimal text")
        pnum = int(pnum)
        if not 0 <= pnum <= 65535: raise ValueError("port must be between 0 and 65535")
        rs = values.get("response_status")
        rb = values.get("response_body", values.get("response_data", ""))
        rp = values.get("response_protocol", "HTTP/1.1")
        rh = values.get("response_headers", [])
        if not isinstance(rp, str) or not rp:
            raise ValueError("response_protocol must be non-empty text")
        if isinstance(rh, dict): rh = list(rh.items())
        if not isinstance(rh, list) or any(not isinstance(pair, (list, tuple)) or len(pair) != 2 or not all(isinstance(x, str) for x in pair) for pair in rh):
            raise ValueError("response_headers must be an ordered list of text pairs or mapping")
        if rs is not None and not isinstance(rs, str): raise ValueError("response_status must be text")
        if not isinstance(rb, str): raise ValueError("response body must be decoded text")
        code = 200
        if rs:
            try: code = int(rs.split(None, 1)[0])
            except (ValueError, IndexError) as exc: raise ValueError("response_status must begin with an HTTP status code") from exc
            if not 100 <= code <= 599: raise ValueError("response_status code must be between 100 and 599")
        supplied = rs is not None
        if rh and not supplied: raise ValueError("response_headers require response_status")
        frame = (b"MRQ3" if supplied else b"MRQ4") + field(m.encode()) + field(u.encode()) + field(v.encode()) + field(d.encode()) + field(str(pnum).encode())
        frame += struct.pack(">I", len(h))
        for name, value in h.items(): frame += field(name.encode()) + field(value.encode())
        frame += field(b.encode())
        if supplied:
            frame += struct.pack(">I", code) + field(rp.encode()) + struct.pack(">I", len(rh))
            for name, value in rh: frame += field(name.encode()) + field(value.encode())
            frame += field(rb.encode())
        return frame
    frames = [encode_stage(item) for item in case.stages]
    wire = frames[0] if len(frames) == 1 else b"MRS1" + struct.pack(">I", len(frames)) + b"".join(frames)
    command = ([str(runner), "--file-profile", str(file_profile_root)]
               if file_profile_root is not None else [str(runner), str(rules)])
    result = subprocess.run(command, input=wire,
                            check=False, capture_output=True)
    # Keep callback delivery distinct from the transaction's stored native
    # RuleMessage list. The callback can be unavailable/empty even when the
    # transaction itself has logged messages; treating that as an empty log
    # would incorrectly pass negative predicates (or miss positive ones).
    observed_ordered = []
    callback_ordered = []
    callback_state = "missing"
    native_calls: dict[int, list[dict[str, object]]] = {}
    native_call_problems: list[str] = []
    stdout = result.stdout.decode("utf-8", errors="replace")
    current_native_stage = 1
    for line in stdout.splitlines():
        parts = line.split("\t")
        if parts[0] == "log_callback" and len(parts) > 1:
            callback_state = parts[1]
        elif parts[0] == "rule" and len(parts) >= 2:
            rule_id = int(parts[1])
            phase = next((p.split("=", 1)[1] for p in parts[2:] if p.startswith("phase=")), None)
            observed_ordered.append({"id": rule_id, "phase": phase, "source": "transaction"})
        elif parts[0] == "log" and len(parts) >= 2 and parts[1].isdigit():
            record = {"id": int(parts[1]), "phase": next((p.split("=", 1)[1] for p in parts[2:] if p.startswith("phase=")), None),
                      "transaction": next((p.split("=", 1)[1] for p in parts[2:] if p.startswith("tx=")), None),
                      "source": "callback"}
            callback_ordered.append(record)
        elif parts[0] in ("request", "response"):
            try:
                if len(parts) < 4 or not parts[2].startswith("intervention=") or not parts[3].startswith("status="):
                    raise ValueError("truncated call-group fields")
                stage_number = current_native_stage
                outcome = int(parts[1])
            except (ValueError, IndexError):
                native_call_problems.append(f"malformed native {parts[0]} record: {line}")
                native_calls.setdefault(current_native_stage, []).append({
                    "stage_index": current_native_stage, "call_group": parts[0],
                    "channel": "native_api_call_return", "status": "invalid",
                    "raw_record": line})
                continue
            native_calls.setdefault(stage_number, []).append({
                "stage_index": stage_number, "call_group": parts[0],
                "channel": "native_api_call_return", "result": outcome,
                "raw_record": line})
        elif parts[0] == "logging":
            try:
                if len(parts) < 4 or not parts[3].startswith("stored_channel="):
                    raise ValueError("truncated logging fields")
                number, outcome = int(parts[1]), int(parts[2])
            except ValueError:
                native_call_problems.append(f"malformed native logging record: {line}")
                raw_stage = parts[1] if len(parts) > 1 else ""
                try: bad_stage = int(raw_stage)
                except ValueError: bad_stage = current_native_stage
                native_calls.setdefault(bad_stage, []).append({
                    "stage_index": bad_stage, "call_group": "LOGGING",
                    "channel": "native_api_call_return", "status": "invalid",
                    "raw_record": line})
                continue
            native_calls.setdefault(number, []).append({
                "stage_index": number, "call_group": "LOGGING",
                "channel": "native_api_call_return", "result": outcome,
                "raw_record": line})
        elif parts[0] == "stage" and len(parts) >= 2:
            try:
                current_native_stage = int(parts[1]) + 1
            except ValueError:
                pass
    stage_records = []
    logging_rows = {}
    stage_markers = []
    if len(case.stages) == 1:
        stage_records = [observed_ordered]
    else:
        # The native runner emits each transaction's rule records before its
        # stage marker. Preserve order and duplicates, including empty stages.
        pending = []
        stage_records = [None] * len(case.stages)
        for line in stdout.splitlines():
            parts = line.split("\t")
            if parts[0] == "rule" and len(parts) >= 2:
                pending.append({"id": int(parts[1]), "phase": next((p.split("=", 1)[1] for p in parts[2:] if p.startswith("phase=")), None), "source": "transaction"})
            elif parts[0] == "stage" and len(parts) >= 3:
                number = int(parts[1])
                if 1 <= number <= len(case.stages) and number not in stage_markers:
                    stage_records[number - 1] = pending
                    stage_markers.append(number)
                else:
                    # Keep malformed/duplicate producer bytes in raw evidence;
                    # do not silently assign them to another stage.
                    stage_markers.append(number)
                pending = []
        if pending:
            raise ValueError("malformed native sequence output: records without stage boundary")
        if pending:
            # Unbounded rule rows cannot be safely attributed to a stage.
            pass
    logging_markers = {}
    logging_integrity = {}
    stored_channels = {}
    logging_seen = set()
    for line in stdout.splitlines():
        parts = line.split("\t")
        if parts[0] == "logging":
            number = None
            try:
                if len(parts) >= 2:
                    number = int(parts[1])
            except ValueError:
                pass
            if number is None or number < 1 or number > len(case.stages):
                continue
            if number in logging_seen:
                logging_integrity[number] = "duplicate"
                continue
            logging_seen.add(number)
            if len(parts) != 4 or parts[3] not in ("stored_channel=observed", "stored_channel=unavailable"):
                logging_integrity[number] = "invalid"
                continue
            try:
                outcome = int(parts[2])
            except ValueError:
                logging_integrity[number] = "invalid"
                continue
            logging_markers[number] = outcome
            logging_integrity[number] = "valid"
            logging_rows[number] = outcome >= 0
            stored_channels[number] = parts[3] == "stored_channel=observed"
    # Transaction records provide the native stage observation even when the
    # optional server callback did not deliver. Preserve duplicates and order.
    observed_ids = {item["id"] for item in observed_ordered}
    failures = evaluate_log_ids(stage.predictions, observed_ids if observed_ordered or callback_state == "registered" else None)
    if len(case.stages) > 1:
        failures = []
        for index, records in enumerate(stage_records):
            ids = {record["id"] for record in records} if records is not None else None
            failures.extend(f"stage {index + 1}: {failure}" for failure in evaluate_log_ids(case.stages[index].predictions, ids))
    status_assertion = evaluate_status(stage.predictions, None)
    supported_predicates = {"log", "status"}
    output = pred if isinstance(pred, dict) else {}
    unsupported_predicates = sorted(set(output) - supported_predicates)
    return {"fixture": source_identity, "ordinal": selected_ordinal,
            "fixture_metadata": dict(stage.fixture_metadata), "test_metadata": dict(stage.test_metadata),
            "prepared_stages": [{"stage_index": item.index, "identity": {"path": source_identity,
                                "ordinal": selected_ordinal, "stage_ordinal": item.index},
                                "metadata": dict(item.stage_metadata), "input": dict(item.input),
                                "expectation_present": item.predictions_present,
                                "expectation": item.predictions} for item in case.stages],
            "rule_id": case.rule_id, "test_id": case.test_id,
            "stage": stage.index, "mapped_input": {"method": method, "uri": uri, "version": version, "version_synthesized": "version" not in fields, "version_original_utf8_hex": version.encode("utf-8").hex(), "version_api_numeric": api_version_for_evidence(version), "dest_addr": dest_addr, "port": port_number, "connection_metadata_synthesized": sorted(set(("dest_addr", "port")) - set(fields)), "headers": list(headers.items()), "headers_supplied": "headers" in fields, "body_supplied": "data" in fields or "body" in fields},
            "response_status_synthesized": False,
            "unsupported_input_fields": sorted(set(unsupported_fields) - {"response_status", "response_body", "response_data"}),
            "expected_log_ids": expected_ids, "unexpected_log_ids": unexpected_ids,
            "observed_log_ids": [item["id"] for item in observed_ordered],
            "observed_log_records": observed_ordered,
            "callback_log_records": callback_ordered,
            "callback_observation": callback_state,
            "log_assertion_failures": failures,
            "status_assertion": status_assertion,
            "missing_observations": (["host_response_status"] if status_assertion and status_assertion["result"] == "missing_observation" else []),
            "unsupported_predicates": unsupported_predicates,
            "fixture_sha256": hashlib.sha256(source_bytes).hexdigest(),
            "stage_observations": [{"stage": i + 1, "observed_log_records": records,
                                    "ordered_native_call_outcomes": native_calls.get(i + 1, []),
                                    "native_call_observation_status": "invalid" if any(
                                        row.get("status") == "invalid" for row in native_calls.get(i + 1, []))
                                        else ("observed" if {row["call_group"] for row in native_calls.get(i + 1, [])} >=
                                              ({"request", "LOGGING"} | ({"response"} if any(
                                                  key in case.stages[i].input for key in
                                                  ("response_status", "response_body", "response_data")) else set()))
                                              else "unavailable"),
                                    "native_stage_runner_result": next((line.split("result=", 1)[1] for line in stdout.splitlines() if line.startswith(f"stage\t{i+1}\t")), None),
                                    "observed_log_ids": [r["id"] for r in records] if records is not None else None,
                                    "logging_completed": logging_rows.get(i + 1, False),
                                    "transaction_association": _native_stage_association(
                                        stdout, i + 1, rules),
                                    "logging_outcome": logging_markers.get(i + 1),
                                    "logging_marker_status": logging_integrity.get(i + 1, "missing"),
                                    "stored_channel_observed": records is not None and stored_channels.get(i + 1, True),
                                    "stage_boundary": (stdout.endswith("\n") and sum(line.startswith(f"stage\t{i+1}\t") for line in stdout.splitlines()) == 1 and
                                                       (len(case.stages) == 1 or stage_markers == list(range(1, len(case.stages) + 1)))),
                                    "log_assertion_failures": evaluate_log_ids(case.stages[i].predictions, {r["id"] for r in records} if records is not None else None),
                                    "status_assertion": evaluate_status(case.stages[i].predictions, None),
                                    "native_result": next((line.split("result=", 1)[1] for line in stdout.splitlines() if line.startswith(f"stage\t{i+1}\t")), None)}
                                   for i, records in enumerate(stage_records)],
            "native_returncode": getattr(result, "returncode", 0),
            "native_stderr": getattr(result, "stderr", b"").decode("utf-8", errors="replace"),
            "native_failure": getattr(result, "stderr", b"").decode("utf-8", errors="replace") if getattr(result, "returncode", 0) else None,
            "native_output": stdout,
            "native_transaction_association": parse_native_transaction_associations(stdout, len(case.stages)),
            "native_call_problems": native_call_problems}


def _native_stage_association(output: str, stage: int, rules: Path) -> dict | None:
    """Validate and bind producer-emitted load identity to each transaction."""
    parsed = parse_native_transaction_associations(output, stage)
    row = next((item for item in parsed["stages"] if item["stage"] == stage), None)
    if not row or row["status"] != "observed":
        return None
    receipt = None
    files = []
    for line in output.splitlines():
        p=line.split("\t")
        try:
            if p[0] == "PROFILE_RECEIPT" and len(p)==10:
                receipt={"schema":int(p[1]),"argv_hex":p[2],"binary_path_hex":p[3],
                         "binary_size":int(p[4]),"binary_sha256":p[5],"profile_path_hex":p[6],
                         "startup_us":int(p[7]),"pid":int(p[8]),"load_instance":p[9]}
            elif p[0] == "PROFILE_FILE" and len(p)==4:
                files.append({"path_hex":p[1],"size":int(p[2]),"sha256":p[3]})
            elif p[0] == "PROFILE_LOAD" and len(p)==4:
                load={"returncode":int(p[1]),"startup_us":int(p[2]),"pid":int(p[3])}
        except (ValueError,IndexError):
            return None
    try:
        profile=Path(bytes.fromhex(receipt["profile_path_hex"]).decode())
        expected=sorted(profile.rglob("*.conf")) if profile.is_dir() else sorted(profile.parent.glob("*.conf"))
        actual={bytes.fromhex(f["path_hex"]).decode():f for f in files}
        valid=(receipt is not None and receipt["schema"]==1 and load["returncode"]>=0
               and load["pid"]==receipt["pid"] and load["startup_us"]==receipt["startup_us"]
               and len(actual)==len(expected) and row.get("load_instance")==receipt["load_instance"]
               and all(str(path.resolve()) in actual and actual[str(path.resolve())]["size"]==path.stat().st_size
                       and actual[str(path.resolve())]["sha256"]==hashlib.sha256(path.read_bytes()).hexdigest()
                       for path in expected))
    except (OSError,ValueError,TypeError,KeyError): valid=False
    profile_identity = None
    startup_observations = None
    if valid:
        # Canonical file list is the producer's in-process pre-load readback;
        # do not inspect opaque loader internals or infer loaded rules.
        profile_identity = {"logical_profile": profile.name,
            "files": sorted([{"path": bytes.fromhex(f["path_hex"]).decode(),
                              "size": f["size"], "sha256": f["sha256"]} for f in files],
                            key=lambda item: item["path"])}
        startup_observations = [["PROFILE_LOAD", str(load["returncode"])],
                                ["ENGINE_STATE", row["engine_state"]["name"]]]
    return {"transaction_id": row["transaction_id"],
            "load_instance": row.get("load_instance"),
            "engine_state": row["engine_state"], "binding": row["binding"],
            "profile_identity": profile_identity,
            "startup_observations": startup_observations,
            "profile_identity_status": "observed" if valid else "invalid",
            "profile_load_receipt": {"producer":receipt,"files":files,"load":locals().get("load")}}


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("fixture", type=Path); p.add_argument("rules", type=Path)
    p.add_argument("runner", type=Path); p.add_argument("test_id")
    p.add_argument("--ordinal", type=int, help="disambiguate duplicate labels by 0-based fixture order")
    a = p.parse_args()
    print(json.dumps(replay(a.fixture, a.rules, a.runner, a.test_id, a.ordinal, Path.cwd()), indent=2))


if __name__ == "__main__":
    main()
