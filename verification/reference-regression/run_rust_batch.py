#!/usr/bin/env python3
"""Replay regression JSON records through the public Rust Engine adapter.

This is independent of run_batch.py/native runner. Original source records are
embedded verbatim in each indexed result; unsupported input is never a pass.
"""
import json
import hashlib
import pathlib
import os
import selectors
import re
import subprocess
import sys

# Share the local v3.0.17 regression runner's PCRE2 matcher. Fixture parser_error
# values are regex predicates, not literal diagnostics (run_batch.py).
from run_batch import pcre_search

CRATE = pathlib.Path(__file__).with_name("rust-replay")
# The upstream v3.0.17 test runner loads this before each fixture's rules
# (regression.cc:189). Preserve it explicitly; do not imply the Rust adapter
# applies it, since its support is not established here.
UPSTREAM_PER_CASE_CONFIG = "SecDebugLogLevel 9\n"
CHILD_TIMEOUT_SECONDS = 30


class JsonNumber(int):
    """Integer retaining its source token for request protocol fields."""
    def __new__(cls, token):
        value = super().__new__(cls, token)
        value.token = token
        return value


class JsonDecimal(float):
    """Decimal retaining its source token for request protocol fields."""
    def __new__(cls, token):
        value = super().__new__(cls, token)
        value.token = token
        return value


def preserve_http_version_token(case):
    request = case.get("request") if isinstance(case, dict) else None
    version = request.get("http_version") if isinstance(request, dict) else None
    if isinstance(version, (JsonNumber, JsonDecimal)):
        request["http_version"] = version.token


def finish_child(child, timeout=CHILD_TIMEOUT_SECONDS):
    """Bound child shutdown and drain every remaining output byte/line."""
    try:
        child.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        child.kill()
        child.wait()
        remainder = child.stdout.read()
        stderr = child.stderr.read()
        return {"kind": "timeout", "stdout": remainder, "stderr": stderr}
    except (OSError, ValueError) as error:
        return {"kind": "wait_error", "detail": str(error)}
    try:
        remainder = child.stdout.read()
        stderr = child.stderr.read()
    except (OSError, ValueError) as error:
        return {"kind": "drain_error", "detail": str(error)}
    extras = remainder.splitlines()
    if child.returncode:
        return {"kind": "abnormal_exit", "returncode": child.returncode, "stderr": stderr,
                "extra_lines": extras}
    if extras:
        return {"kind": "extra_output", "extra_lines": extras, "stderr": stderr}
    return {"kind": "ok", "stderr": stderr}


def read_child_line(child, timeout=CHILD_TIMEOUT_SECONDS):
    """Read one complete response without allowing a wedged adapter to hang."""
    with selectors.DefaultSelector() as selector:
        selector.register(child.stdout, selectors.EVENT_READ)
        if not selector.select(timeout):
            raise TimeoutError("bridge_response_timeout")
        return child.stdout.readline()


def hx(value):
    return value.encode("utf-8").hex()


def upstream_body_bytes(chunks):
    """Mirror regression_test.cc C-string insertion for each body chunk."""
    return b"".join(chunk.encode("utf-8").split(b"\0", 1)[0] for chunk in chunks)


def engine_rule_source(rules):
    """Match regression_test.cc: append each decoded JSON rule and LF."""
    return "".join(rule + "\n" for rule in rules)


def assertion_dispositions(expected, actual=None):
    """Never infer assertion success from a partial Rust observation."""
    provenance = {
        "source": "fixture expected object retained from original JSON record",
        "actual_source": "public Rust adapter observations only; no native assertion evaluator",
    }
    if not isinstance(expected, dict):
        return {"case": {"expected": expected, "disposition": "not_comparable",
                         "mapping": None, "provenance": provenance,
                         "reason": "expected value is not a per-assertion object"}}
    # Deliberately define the missing mapping per key, rather than treating a
    # similarly named phase result as evidence for a fixture assertion.
    result = {str(key): {"expected": value, "disposition": "not_evaluated",
                       "mapping": None, "provenance": provenance,
                       "reason": "no verified assertion-to-public-observation mapping"}
            for key, value in expected.items()}
    # A failed/gated prerequisite means later phases were not run. Preserve
    # their original expectations, but do not score any assertion from partial
    # observations (including an earlier phase's intervention status).
    if isinstance(actual, dict) and actual.get("kind") in (
            "stage_execution_error", "frame_error", "not_available"):
        for key, value in expected.items():
            result[str(key)].update(expected=value, disposition="not_evaluated",
                                    reason="prerequisite or stage execution did not complete")
        return result
    # The runner's actions() updates status from each actual intervention;
    # therefore the last phase outcome carrying a status is authoritative.
    # Continue does not imply an HTTP status.
    if "http_code" in result and isinstance(expected["http_code"], int) and not isinstance(expected["http_code"], bool) and isinstance(actual, dict):
        intervention = next((s for s in reversed(actual.get("stages", []))
                             if isinstance(s, dict) and isinstance(s.get("status"), int) and not isinstance(s.get("status"), bool)), None)
        if intervention is not None:
            result["http_code"] = {"expected": expected["http_code"], "actual": intervention["status"],
                                   "disposition": "matched" if expected["http_code"] == intervention["status"] else "mismatched",
                                   "mapping": "last public phase Outcome carrying an intervention status",
                                   "provenance": provenance}
    if "parser_error" in result:
        value = expected["parser_error"]
        entry = {"expected": value, "mapping": "fixture PCRE2 parser_error predicate against structured Engine load diagnostic; v3.0.17 regression runner matcher contract",
                 "provenance": provenance}
        if not isinstance(value, str) or not value:
            entry.update(disposition="malformed_input", reason="parser_error predicate must be a non-empty string")
        elif not isinstance(actual, dict):
            entry.update(disposition="unavailable_evidence", reason="no structured load result")
        elif actual.get("kind") == "load_rejection" and actual.get("attempted") == "load" and isinstance(actual.get("reason"), str):
            entry["actual"] = actual["reason"]
            try:
                matched = pcre_search(value.encode("utf-8"), actual["reason"].encode("utf-8"))
            except (ValueError, UnicodeError) as error:
                entry.update(disposition="malformed_input", reason=str(error))
            except (OSError, RuntimeError, subprocess.SubprocessError) as error:
                entry.update(disposition="matcher_unavailable", reason=str(error))
            else:
                entry["disposition"] = "matched" if matched else "mismatched"
        elif actual.get("kind") == "acceptance":
            entry.update(disposition="mismatched", reason="reliable Engine load accepted; parser error did not occur")
        elif actual.get("kind") == "load_rejection":
            entry.update(disposition="unavailable_evidence", reason="load rejection protocol lacks verified structured diagnostic")
        else:
            entry.update(disposition="unavailable_evidence", reason="no reliable structured Engine load result")
        result["parser_error"] = entry
    return result


def compare_prepared_records(left, right, reliable_fields):
    """Add a conservative side-by-side report for already prepared records.

    `reliable_fields` explicitly names public observation fields with a
    caller-supplied reliability boolean. It never changes source assertions.
    """
    if not isinstance(left, dict) or not isinstance(right, dict):
        raise ValueError("prepared_record_must_be_object")
    if not isinstance(reliable_fields, dict):
        raise ValueError("reliable_fields_must_be_object")
    def identity(record):
        return {key: record.get(key) for key in ("case_id", "source", "source_sha256", "ordinal")}
    def stages(record):
        actual = record.get("actual")
        return actual.get("stages", []) if isinstance(actual, dict) and isinstance(actual.get("stages", []), list) else []
    comparisons = []
    for name, spec in reliable_fields.items():
        if not isinstance(spec, dict):
            raise ValueError("field_spec_must_be_object")
        if "public" not in spec or "reliable" not in spec:
            disposition = "unknown"
        elif spec.get("public") is not True and spec.get("public") is not False:
            disposition = "invalid"
        elif spec.get("public") is False:
            disposition = "internal_only"
        elif spec.get("reliable") is False:
            disposition = "unreliable"
        elif spec.get("reliable") is not True:
            disposition = "invalid"
        else:
            key = spec.get("stage")
            if not isinstance(key, str) or not key:
                raise ValueError("field_stage_required")
            def value_for(record):
                found = [stage for stage in stages(record) if isinstance(stage, dict) and stage.get("stage") == key]
                if not found:
                    return None
                # A requested stage must identify one observation. Selecting
                # the last duplicate would silently discard earlier evidence.
                if len(found) != 1:
                    return _AMBIGUOUS
                value = found[0].get(name)
                if name == "status" and (not isinstance(value, int) or isinstance(value, bool) or not 100 <= value <= 999):
                    return _INVALID
                return value
            a, b = value_for(left), value_for(right)
            if a is _INVALID or b is _INVALID:
                disposition = "invalid"
            elif a is _AMBIGUOUS or b is _AMBIGUOUS:
                disposition = "not_comparable"
            elif a is None or b is None:
                disposition = "not_comparable"
            else:
                disposition = "equal" if a == b else "different"
        comparisons.append({"field": name, "stage": spec.get("stage"), "disposition": disposition,
                            "left": None, "right": None})
        if disposition in ("equal", "different"):
            comparisons[-1]["left"] = a
            comparisons[-1]["right"] = b
    return {"comparison": {"scope": "declared_public_fields_only", "whole_case_equivalence": "not_inferred",
                           "left": {"identity": identity(left), "assertion": left.get("assertion"), "observation": left.get("observation"), "provenance": left.get("provenance")},
                           "right": {"identity": identity(right), "assertion": right.get("assertion"), "observation": right.get("observation"), "provenance": right.get("provenance")},
                           "fields": comparisons}}


_INVALID = object()
_AMBIGUOUS = object()


def fixture_field_dispositions(case):
    """Describe presence/handling even when a case cannot be framed or replayed."""
    if not isinstance(case, dict):
        return {"record": "not_an_object; original source bytes retained"}
    result = {}
    # Report every supplied top-level key, including fixture metadata not
    # interpreted by this adapter.  Preserve nested keys instead of asserting
    # that e.g. response or client/server were absent in every fixture.
    for field, value in case.items():
        result[field] = "supplied_and_preserved; not_consumed"
        if isinstance(value, dict):
            for child in value:
                result[f"{field}.{child}"] = "supplied_and_preserved; not_consumed"
    if isinstance(case.get("rules"), list):
        result["rules"] = "supplied_and_preserved_in_original_record; decoded strings and source conversion recorded"
    request = case.get("request")
    for field in ("method", "uri", "headers", "body"):
        if not isinstance(request, dict) or field not in request:
            result[f"request.{field}"] = "not_supplied"
        else:
            result[f"request.{field}"] = "supplied_to_engine" if field in ("method", "uri", "headers", "body") and (field != "body" or isinstance(request.get(field), list)) else "supplied_but_not_consumed"
    if isinstance(request, dict):
        for field in request:
            if field not in ("method", "uri", "headers", "body", "http_version"):
                result[f"request.{field}"] = "supplied_but_not_consumed"
            elif field == "http_version":
                result[f"request.{field}"] = "supplied_to_engine_as_protocol_bytes" if isinstance(request[field], str) else "supplied_but_not_consumed"
    response = case.get("response")
    if response is None:
        result["response"] = "not_supplied"
        for field in ("status", "protocol", "headers", "body"):
            result[f"response.{field}"] = "not_supplied"
    elif not isinstance(response, dict):
        result["response"] = "unsupported_input; not_consumed"
    else:
        result["response"] = "supplied_to_engine; consumed only if replay reaches response phase"
        supported = {
            "status": response.get("status") is None or (isinstance(response.get("status"), int) and not isinstance(response.get("status"), bool) and 100 <= response["status"] <= 999),
            "protocol": response.get("protocol") is None or isinstance(response.get("protocol"), str),
            "headers": response.get("headers") is None or (isinstance(response.get("headers"), dict) and all(isinstance(k, str) and isinstance(v, str) for k, v in response["headers"].items())),
            "body": response.get("body") is None or (isinstance(response.get("body"), list) and all(isinstance(part, str) for part in response["body"])),
        }
        for field, valid in supported.items():
            if field not in response:
                disposition = "not_supplied"
            elif not valid:
                disposition = "unsupported_input; not_consumed"
            elif response[field] is None:
                # The frame uses the absence sentinel for explicit null, so
                # original fixture presence is retained but no value reaches Engine.
                disposition = "explicit_null_encoded_as_absence; not_consumed"
            else:
                disposition = "supplied_to_engine; consumed only if replay reaches response phase"
            result[f"response.{field}"] = disposition
    for section, mapping in (("client", {"ip": "remote_addr", "port": "remote_port"}), ("server", {"ip": "server_addr", "port": "server_port"})):
        values = case.get(section)
        if isinstance(values, dict):
            for key, target in mapping.items():
                if key in values:
                    result[f"{section}.{key}"] = f"supplied_to_engine_as_{target}_bytes" if isinstance(values[key], (str, int)) and not isinstance(values[key], bool) else "supplied_but_not_consumed"
    if "expected" in case:
        result["expected"] = "retained; assertions not evaluated"
    return result


def ordered_header_pairs(value):
    """Accept legacy objects or staged ordered pairs without collapsing duplicates."""
    if isinstance(value, dict):
        return list(value.items())
    if isinstance(value, list) and all(isinstance(pair, (list, tuple)) and len(pair) == 2
                                       and all(isinstance(item, str) for item in pair)
                                       for pair in value):
        return value
    raise ValueError("unsupported_header_pairs")


def frame(case):
    if not isinstance(case, dict):
        raise ValueError("case_not_object")
    request = case.get("request")
    rules = case.get("rules")
    if not isinstance(request, dict) or not isinstance(rules, list):
        raise ValueError("missing_request_or_rules")
    method, uri, headers = request.get("method"), request.get("uri"), request.get("headers")
    if not isinstance(method, str) or not isinstance(uri, str) or not isinstance(headers, (dict, list)):
        raise ValueError("unsupported_request_method_uri_or_headers")
    headers = ordered_header_pairs(headers)
    if not all(isinstance(k, str) and isinstance(v, str) for k, v in headers):
        raise ValueError("unsupported_header_value")
    if not all(isinstance(rule, str) for rule in rules):
        raise ValueError("unsupported_rule_value")
    # JSON fixtures encode rules as an array of strings, not as a SecLang
    # source file. Preserve each decoded string exactly on the wire; the Rust
    # adapter must join them to form the source accepted by Engine::load.
    fields = [str(len(rules))]
    for rule in rules:
        fields.append(hx(rule))
    fields.extend((hx(method), hx(uri), str(len(headers))))
    for name, value in headers:
        fields.extend((hx(name), hx(value)))
    # Request connection metadata and body use an explicit optional-byte
    # marker (+hex versus -), so absent and supplied-empty remain distinct.
    def optional_bytes(value):
        if value is None: return "-"
        if isinstance(value, (str, int)) and not isinstance(value, bool): return "+" + hx(str(value))
        raise ValueError("unsupported_connection_field")
    client, server = case.get("client", {}), case.get("server", {})
    for obj, keys in ((client, ("ip", "port")), (server, ("ip", "port"))):
        if not isinstance(obj, dict): raise ValueError("unsupported_connection_object")
        for key in keys: fields.append(optional_bytes(obj.get(key)))
    fields.append(optional_bytes(request.get("http_version")))
    body = request.get("body")
    if "body" not in request: fields.extend(("0", ""))
    elif isinstance(body, list) and all(isinstance(chunk, str) for chunk in body):
        fields.extend(("1", upstream_body_bytes(body).hex()))
    else: raise ValueError("unsupported_request_body; expected array of strings")
    # Append-only response extension: -1 means no status was supplied; zero
    # counts distinguish absent collections from explicitly empty ones.
    response = case.get("response")
    if response is None:
        fields.extend(("-1", "-", "-1", "-1"))
    else:
        if not isinstance(response, dict):
            raise ValueError("unsupported_response")
        status = response.get("status")
        response_headers = response.get("headers")
        if response_headers is not None:
            response_headers = ordered_header_pairs(response_headers)
        response_body = response.get("body")
        if status is not None and (not isinstance(status, int) or isinstance(status, bool) or not 100 <= status <= 999):
            raise ValueError("unsupported_response_status")
        if response_headers is not None and (not all(isinstance(k, str) and isinstance(v, str) for k, v in response_headers)):
            raise ValueError("unsupported_response_headers")
        if response_body is not None and (not isinstance(response_body, list) or not all(isinstance(part, str) for part in response_body)):
            raise ValueError("unsupported_response_body")
        response_protocol = response.get("protocol")
        if response_protocol is not None and not isinstance(response_protocol, str):
            raise ValueError("unsupported_response_protocol")
        protocol_field = "-" if response_protocol is None else "+" + hx(response_protocol)
        fields.extend((str(status) if status is not None else "-1", protocol_field, str(len(response_headers) if response_headers is not None else -1)))
        if response_headers is not None:
            for name, value in response_headers:
                fields.extend((hx(name), hx(value)))
        fields.append(str(len(response_body) if response_body is not None else -1))
        if response_body is not None:
            fields.extend(hx(part) for part in response_body)
    return "\t".join(fields)


def parse_observation(observation):
    """Expose actual adapter outcomes without treating them as fixture assertions."""
    acceptance, separator, stages = observation.partition(";stages=")
    if not separator or acceptance not in ("accepted=true", "accepted=false"):
        return {"kind": "diagnostic", "diagnostic": observation}
    parsed_stages = []
    expected_order = ["request_headers", "request_body", "response_headers", "response_body", "logging"]
    for stage in stages.split("|"):
        name, equals, result = stage.partition("=")
        if not equals or len(parsed_stages) >= len(expected_order) or name != expected_order[len(parsed_stages)]:
            return {"kind": "diagnostic", "diagnostic": observation}
        entry = {"stage": name}
        if result == "continue":
            entry["result"] = "continue"
        elif result.startswith("deny(status=") and result.endswith(")"):
            fields = result[len("deny(status="):-1].split(";rule_id=")
            if len(fields) != 2 or not all(value.isdecimal() for value in fields):
                return {"kind": "diagnostic", "diagnostic": observation}
            entry.update({"result": "deny", "status": int(fields[0]), "rule_id": int(fields[1])})
        elif result.startswith("redirect(status=") and result.endswith(")"):
            fields = result[len("redirect(status="):-1].split(";rule_id=")
            if len(fields) != 2:
                return {"kind": "diagnostic", "diagnostic": observation}
            status_text, tail = fields
            rule_text, sep, path_field = tail.partition(";path_hex=")
            if not sep or not status_text.isdecimal() or not rule_text.isdecimal() or len(path_field) % 2:
                return {"kind": "diagnostic", "diagnostic": observation}
            try:
                path = bytes.fromhex(path_field)
            except ValueError:
                return {"kind": "diagnostic", "diagnostic": observation}
            if not path.startswith(b"/fruit/"):
                return {"kind": "diagnostic", "diagnostic": observation}
            entry.update({"result": "redirect", "status": int(status_text), "rule_id": int(rule_text), "path_utf8_hex": path.hex()})
        elif (result.startswith("request_body_rejected(status=") or result.startswith("response_body_rejected(status=")) and result.endswith(")"):
            rejection_kind, _, tail = result.partition("(status=")
            value = tail[:-1]
            if not value.isdecimal():
                return {"kind": "diagnostic", "diagnostic": observation}
            entry.update({"result": rejection_kind, "status": int(value)})
        else:
            return {"kind": "diagnostic", "diagnostic": observation}
        parsed_stages.append(entry)
    if [entry["stage"] for entry in parsed_stages] != expected_order:
        return {"kind": "diagnostic", "diagnostic": observation}
    if (acceptance == "accepted=true") != all(entry["result"] != "deny" for entry in parsed_stages):
        return {"kind": "diagnostic", "diagnostic": observation}
    return {"kind": "acceptance" if acceptance.endswith("true") else "rejection",
            "stages": parsed_stages}


def parse_stage_error(diagnostic):
    """Parse ordered bridge evidence without converting skipped phases to calls."""
    fields = dict(part.split("=", 1) for part in diagnostic.split(";") if "=" in part)
    attempted = fields.get("attempted")
    try:
        completed = bytes.fromhex(fields.get("completed_hex", "")).decode("utf-8")
    except (ValueError, UnicodeError):
        completed = ""
        malformed_completed = True
    else:
        malformed_completed = False
    skipped = fields.get("skipped", "")
    order = ["request_headers", "request_body", "response_headers", "response_body", "logging"]
    def unknown():
        return {"kind": "stage_execution_error", "diagnostic": diagnostic,
                "attempted": None, "completed": [], "skipped": [], "failed": None}
    if not attempted:
        return unknown()
    if malformed_completed:
        return unknown()
    padding = "|".join(name + "=continue" for name in ["request_headers", "request_body", "response_headers", "response_body", "logging"][len(completed.split("|")):] if completed)
    normalized = completed + ("|" + padding if padding else "")
    parsed_completed = parse_observation("accepted=" + ("false" if "=deny(" in completed else "true") + ";stages=" + normalized) if completed else {"stages": []}
    if "stages" not in parsed_completed:
        return unknown()
    completed_names = [part.partition("=")[0] for part in completed.split("|")] if completed else []
    skipped_names = skipped.split(",") if skipped else []
    failed = fields.get("failed") or fields.get("reason")
    if (attempted not in order or not failed or len(completed_names) >= len(order)
            or completed_names != order[:len(completed_names)]
            or attempted != order[len(completed_names)]):
        return unknown()
    if skipped_names != order[len(completed_names) + 1:]:
        return unknown()
    result = {"kind": "stage_execution_error", "attempted": attempted,
              "completed": parsed_completed["stages"][:len(completed.split("|"))] if completed else [],
              "failed": failed,
              "skipped": skipped_names,
              "diagnostic": diagnostic}
    # Additive evidence only: archived Display-only errors remain untyped. Never
    # derive a Rust variant from wording or call skipped phases completed.
    origin = fields.get("failure_origin")
    if origin == "engine_phase" and re.fullmatch(r"TransactionError::[A-Za-z]+", fields.get("error_type", "")):
        try:
            debug = bytes.fromhex(fields["error_debug_hex"]).decode("utf-8")
        except (KeyError, ValueError, UnicodeError):
            pass
        else:
            if debug:
                result["error_observation"] = dict(origin=origin, type=fields["error_type"], debug=debug)
    elif origin == "host_attachment":
        try:
            display = bytes.fromhex(fields["error_display_hex"]).decode("utf-8")
        except (KeyError, ValueError, UnicodeError):
            pass
        else:
            if display:
                result["error_observation"] = dict(origin=origin, display=display)
    return result


def parse_load_error(diagnostic):
    fields = dict(part.split("=", 1) for part in diagnostic.split(";") if "=" in part)
    if fields.get("attempted") != "load":
        return {"kind": "load_rejection", "diagnostic": diagnostic,
                "attempted": None, "completed": [], "skipped": [], "reason": diagnostic}
    skipped = fields.get("skipped", "")
    expected = ["request_headers", "request_body", "response_headers", "response_body", "logging"]
    skipped_names = skipped.split(",") if skipped else []
    if skipped_names != expected or not fields.get("reason"):
        return {"kind": "load_rejection", "diagnostic": diagnostic,
                "attempted": None, "completed": [], "skipped": [], "reason": diagnostic}
    return {"kind": "load_rejection", "diagnostic": diagnostic,
            "attempted": "load", "completed": [], "skipped": skipped_names,
            "reason": fields["reason"]}


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: run_rust_batch.py REGRESSION_DIRECTORY")
    root = pathlib.Path(sys.argv[1]).resolve()
    # Build failures must not erase the input inventory. Emit one retained row
    # per decodable source record before returning, with stable source identity.
    build = subprocess.run(["cargo", "build", "--locked", "--quiet", "--manifest-path", str(CRATE / "Cargo.toml")],
                           text=True, capture_output=True)
    if build.returncode:
        for path in sorted(root.rglob("*.json")):
            raw = None
            try:
                raw = path.read_bytes()
                records = json.loads(raw.decode("utf-8"), parse_float=JsonDecimal, parse_int=JsonNumber)
            except (OSError, UnicodeError, json.JSONDecodeError) as error:
                print(json.dumps({"source": str(path), "root": str(root),
                                  "path": str(path.relative_to(root)),
                                  "source_file_sha256": hashlib.sha256(raw).hexdigest() if raw is not None else None,
                                  "ordinal": None, "disposition": "file_error",
                                  "hash_unavailable_reason": "file_read_failed" if raw is None else None,
                                  "stage_error": str(error), "prior_evidence": None}))
                continue
            if not isinstance(records, list):
                print(json.dumps({"source": str(path), "source_file_sha256": hashlib.sha256(raw).hexdigest(),
                                  "root": str(root), "path": str(path.relative_to(root)),
                                  "ordinal": None, "disposition": "invalid_fixture_shape",
                                  "stage_error": "top-level JSON value is not an array", "prior_evidence": None}))
                continue
            digest = hashlib.sha256(raw).hexdigest()
            for ordinal, record in enumerate(records):
                print(json.dumps({"source": f"{path}:{ordinal}", "root": str(root),
                                  "path": str(path.relative_to(root)), "ordinal": ordinal,
                                  "source_file_sha256": digest, "original_record": record,
                                  "expected": record.get("expected") if isinstance(record, dict) else None,
                                  "assertions": assertion_dispositions(record.get("expected") if isinstance(record, dict) else None),
                                  "disposition": "build_error", "stage_error": build.stderr,
                                  "prior_evidence": None}, sort_keys=True, ensure_ascii=False))
        print(build.stderr, file=sys.stderr)
        return build.returncode
    target_dir = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", CRATE.parents[2] / "target"))
    binary = target_dir / "debug/modsec-reference-regression-replay"
    executable_identity = {
        "binary_path": str(binary.resolve()) if binary.is_file() else None,
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest() if binary.is_file() else None,
        "cargo_locked": True,
        "lockfile_sha256": hashlib.sha256((CRATE.parents[2] / "Cargo.lock").read_bytes()).hexdigest(),
    }
    # Keep one public-Engine process for the entire inventory. Each framed line
    # still creates an independent transaction in the adapter.
    runner_error = None
    try:
        runner = subprocess.Popen([str(binary)], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=subprocess.PIPE, text=True, bufsize=1)
    except (OSError, ValueError) as error:
        runner = None
        runner_error = f"bridge_start_error:{error}"
    totals = {"cases": 0, "replayed": 0, "unsupported": 0, "errors": 0, "dispositions": {}}
    bridge_failed = False
    pending = []
    for path in sorted(root.rglob("*.json")):
        raw = None
        try:
            raw = path.read_bytes()
            decoder = json.JSONDecoder(parse_float=JsonDecimal, parse_int=JsonNumber)
            source_text = raw.decode("utf-8")
            records = json.loads(source_text, parse_float=JsonDecimal, parse_int=JsonNumber)
        except (OSError, UnicodeError, json.JSONDecodeError) as e:
            print(json.dumps({"source": str(path), "root": str(root), "path": str(path.relative_to(root)),
                              "ordinal": None,
                              "source_file_sha256": hashlib.sha256(raw).hexdigest() if raw is not None else None,
                              "disposition": "file_error", "stage_error": str(e),
                              "prior_evidence": None,
                              "hash_unavailable_reason": "file_read_failed" if raw is None else None}))
            totals["errors"] += 1
            continue
        if not isinstance(records, list):
            print(json.dumps({"source": str(path), "root": str(root), "path": str(path.relative_to(root)),
                              "ordinal": None, "source_file_sha256": hashlib.sha256(raw).hexdigest(),
                              "disposition": "invalid_fixture_shape", "original": records,
                              "stage_error": "top-level JSON value is not an array", "prior_evidence": None}))
            totals["errors"] += 1
            continue
        cursor = 0
        while cursor < len(source_text) and source_text[cursor].isspace():
            cursor += 1
        if cursor >= len(source_text) or source_text[cursor] != "[":
            print(json.dumps({"source": str(path), "root": str(root), "path": str(path.relative_to(root)),
                              "ordinal": None, "source_file_sha256": hashlib.sha256(raw).hexdigest(),
                              "disposition": "invalid_fixture_shape", "reason": "record array source not found",
                              "stage_error": "record array source not found", "prior_evidence": None}))
            totals["errors"] += 1
            continue
        cursor += 1
        for index, case in enumerate(records):
            preserve_http_version_token(case)
            source_id = f"{path}:{index}"
            while cursor < len(source_text) and (source_text[cursor].isspace() or source_text[cursor] == ","):
                cursor += 1
            start = cursor
            _, cursor = decoder.raw_decode(source_text, cursor)
            raw_record = source_text[start:cursor].encode("utf-8")
            raw_start = len(source_text[:start].encode("utf-8"))
            raw_end = raw_start + len(raw_record)
            try:
                wire = frame(case)
            except (ValueError, TypeError) as e:
                item = {"source": source_id, "root": str(root), "path": str(path.relative_to(root)), "ordinal": index, "source_file_sha256": hashlib.sha256(raw).hexdigest(), "source_record_byte_range": [raw_start, raw_end], "source_record_utf8_hex": raw_record.hex(), "original_record": case, "upstream_per_case_config_utf8_hex": hx(UPSTREAM_PER_CASE_CONFIG), "rust_config_applied": False, "disposition": "unsupported_input", "reason": str(e), "expected": case.get("expected") if isinstance(case, dict) else None, "assertions": assertion_dispositions(case.get("expected") if isinstance(case, dict) else None), "field_disposition": fixture_field_dispositions(case)}
                totals["unsupported"] += 1
            else:
                line = ""
                bridge_error = None
                if runner_error:
                    bridge_error = runner_error
                elif bridge_failed:
                    bridge_error = "bridge_unavailable_after_prior_io_failure"
                else:
                    try:
                        runner.stdin.write(wire + "\n")
                        runner.stdin.flush()
                        line = read_child_line(runner).rstrip("\n")
                        if not line:
                            bridge_error = "bridge_eof_before_response"
                    except (BrokenPipeError, OSError, ValueError, TimeoutError) as error:
                        bridge_error = f"bridge_io_error:{error}"
                        try:
                            runner.kill()
                        except OSError:
                            pass
                    if bridge_error:
                        bridge_failed = True
                if bridge_error or not line.startswith(("observed\t", "frame_error\t", "load_error\t", "execution_error\t")):
                    item = {"source": source_id, "root": str(root), "path": str(path.relative_to(root)), "ordinal": index, "source_file_sha256": hashlib.sha256(raw).hexdigest(), "source_record_byte_range": [raw_start, raw_end], "source_record_utf8_hex": raw_record.hex(), "original_record": case, "upstream_per_case_config_utf8_hex": hx(UPSTREAM_PER_CASE_CONFIG), "rust_config_applied": False, "disposition": "adapter_error",
                            "stdout": line, "reason": bridge_error, "stage_error": bridge_error, "expected": case.get("expected"), "assertions": assertion_dispositions(case.get("expected"), None), "field_disposition": fixture_field_dispositions(case)}
                    totals["errors"] += 1
                else:
                    status, _, observation = line.partition("\t")
                    if status != "observed":
                        kinds = {"frame_error": "frame_error", "load_error": "load_rejection", "execution_error": "stage_execution_error"}
                        actual = (parse_load_error(observation) if status == "load_error" else
                                  parse_stage_error(observation) if status == "execution_error" else
                                  {"kind": kinds[status], "diagnostic": observation})
                        disposition = "rust_rejected" if status == "load_error" else "adapter_error"
                    else:
                        actual = parse_observation(observation)
                        disposition = "all_phases_observed_incomplete"
                    item = {"source": source_id, "root": str(root), "path": str(path.relative_to(root)), "ordinal": index, "source_file_sha256": hashlib.sha256(raw).hexdigest(), "source_record_byte_range": [raw_start, raw_end], "source_record_utf8_hex": raw_record.hex(), "original_record": case, "disposition": disposition,
                            "observation": observation, "actual": actual, "expected": case.get("expected"), "assertions": assertion_dispositions(case.get("expected"), actual),
                            "fixture_rule_strings_utf8_hex": [hx(rule) for rule in case["rules"]],
                            # regression_test.cc appends every JSON rule string
                            # followed by LF; retain the precise source bytes
                            # handed to Engine::load as well as each element.
                            "engine_rule_source_utf8_hex": hx(engine_rule_source(case["rules"])),
                            "phase1_request": {"method": case["request"]["method"], "uri": case["request"]["uri"], "headers": case["request"]["headers"]},
                            "source_to_engine_rule_conversion": "fixture JSON strings decoded and each followed by LF; matches upstream regression_test.cc update_rules_from_yajl_node; engine_rule_source_utf8_hex is exact Engine::load input, not original JSON bytes",
                            "upstream_per_case_config_utf8_hex": hx(UPSTREAM_PER_CASE_CONFIG),
                            "rust_config_applied": False,
                            "field_disposition": fixture_field_dispositions(case)}
                    # A stage execution failure is not a completed replay. Keep
                    # its source row and diagnostic, but account it as an error.
                    if status == "execution_error":
                        # Preserve the engine's stage error as an observation,
                        # while marking each original assertion unevaluated.
                        # An execution error is neither a pass nor a fixture
                        # adapter failure and must not erase per-key expectations.
                        item["disposition"] = "stage_execution_error"
                        item["assertions"] = assertion_dispositions(case.get("expected"), actual)
                        totals["errors"] += 1
                    else:
                        totals["replayed"] += 1
            item["producer_scope"] = {
                "schema": "rust-batch-scope-v3", "producer": "run_rust_batch.py",
                "producer_sha256": hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest(),
                "crate_manifest": str(CRATE / "Cargo.toml"),
                "crate_manifest_sha256": hashlib.sha256((CRATE / "Cargo.toml").read_bytes()).hexdigest(),
                "runtime_identity": executable_identity,
                "fixture_identity": {"root": str(root), "path": str(path.relative_to(root)),
                                     "source_file_sha256": hashlib.sha256(raw).hexdigest(), "ordinal": index},
                "configuration": {"upstream_per_case_config_utf8_hex": hx(UPSTREAM_PER_CASE_CONFIG),
                                  "rust_config_applied": False},
                "load_evidence": ("actual.kind" if item.get("actual") else "unavailable"),
                "initial_state": {"kind": "fresh_transaction_per_fixture_record"},
                "transaction_order": {"source_ordinal": index, "child_invocation": 0},
                "phase_order": (list(item.get("actual", {}).get("stages", []))
                                if isinstance(item.get("actual"), dict) and isinstance(item["actual"].get("stages"), list)
                                else item.get("actual", {}).get("completed") if isinstance(item.get("actual"), dict)
                                else None),
            }
            totals["cases"] += 1
            pending.append((item, source_id, wire if 'wire' in locals() else None))
    child_state = {"kind": "start_error", "detail": runner_error} if runner is None else {"kind": "ok"}
    if runner is not None:
        try:
            runner.stdin.close()
        except (OSError, ValueError) as error:
            child_state = {"kind": "close_error", "detail": str(error)}
        if child_state["kind"] == "ok":
            try:
                child_state = finish_child(runner)
            except (OSError, ValueError) as error:
                child_state = {"kind": "wait_error", "detail": str(error)}
    if child_state["kind"] != "ok":
        # Rows are provisional until EOF, process exit and trailing output are
        # checked. A late failure invalidates every streamed observation.
        for item, _source, _wire in pending:
            if item.get("disposition") == "all_phases_observed_incomplete" or item.get("disposition") == "rust_rejected":
                item["disposition"] = "adapter_error"
                item["prior_evidence"] = item.get("actual", item.get("observation"))
                item["actual"] = {"kind": "not_available", "diagnostic": "child_lifecycle_failure"}
                item["stage_error"] = child_state
                item["reason"] = child_state["kind"]
                item["assertions"] = assertion_dispositions(item.get("expected"), None)
                totals["replayed"] -= 1
                totals["errors"] += 1
    disposition_counts = {}
    for item, _source, _wire in pending:
        disposition = item["disposition"]
        disposition_counts[disposition] = disposition_counts.get(disposition, 0) + 1
        print(json.dumps(item, sort_keys=True, ensure_ascii=False))
    if child_state["kind"] != "ok":
        print(json.dumps({"disposition": "adapter_process_error", **child_state}))
    totals["dispositions"] = disposition_counts
    print(json.dumps({"summary": totals}, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
