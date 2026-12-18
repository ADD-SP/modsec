#!/usr/bin/env python3
"""Execute a source-bound FTW test's ordered stages on both local engines.

Input is the previously parsed, inert CRS inventory JSON. Source YAML is only
read and hashed; no HTTP request, fixture hook, server, or container is run.
Unsupported FTW materialization stays visible in each stage record.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
from pathlib import Path
import subprocess
from typing import Any
from urllib.parse import unquote_plus

from explicit_execution import execute
from host_response import plan_stages
from stored_observations import ObservationError, parse_stored_snapshots


INVENTORY_SHA256 = "ae9579df1f8dcca89f00e22bdc229be0c166b83bb51d396c896d7dbbd2ca8391"
ALLOWED_INPUTS = {
    "method", "uri", "version", "protocol", "dest_addr", "port", "headers",
    "ordered_headers", "data", "body", "response_status", "response_headers",
    "response_body", "response_data",
}


class SourceError(ValueError):
    """Invalid inventory, source binding, or stage input."""


def _unique(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise SourceError("duplicate JSON key: " + key)
        result[key] = value
    return result


def read_inventory(path: Path, source_root: Path, source_path: str,
                   ordinal: int, expected_sha256: str = INVENTORY_SHA256) -> tuple[dict[str, Any], dict[str, Any]]:
    """Bind one test by path/hash/ordinal and verify the original YAML bytes."""
    raw = path.read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != expected_sha256:
        raise SourceError(f"inventory SHA-256 mismatch: {digest}")
    try:
        inventory = json.loads(raw, object_pairs_hook=_unique)
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise SourceError("invalid inventory JSON") from error
    if not isinstance(inventory, dict) or inventory.get("root") != str(source_root):
        raise SourceError("inventory root does not match selected source root")
    matches = [row for row in inventory.get("files", [])
               if isinstance(row, dict) and row.get("path") == source_path]
    if len(matches) != 1 or matches[0].get("status") != "parsed":
        raise SourceError("source path is absent, ambiguous, or not parsed in inventory")
    file_row = matches[0]
    root = source_root.resolve(strict=True)
    fixture = (root / source_path).resolve(strict=True)
    if root not in fixture.parents or not fixture.is_file():
        raise SourceError("source path escapes the authorized fixture root")
    actual_source_sha = hashlib.sha256(fixture.read_bytes()).hexdigest()
    if actual_source_sha != file_row.get("sha256"):
        raise SourceError("original source bytes do not match inventory SHA-256")
    tests = file_row.get("tests")
    if not isinstance(tests, list) or type(ordinal) is not int or ordinal < 0 or ordinal >= len(tests):
        raise SourceError("test ordinal is outside the source inventory")
    test = tests[ordinal]
    identity = test.get("identity") if isinstance(test, dict) else None
    if (not isinstance(identity, dict) or identity.get("path") != source_path or
            identity.get("sha256") != actual_source_sha or identity.get("ordinal") != ordinal):
        raise SourceError("test identity does not bind to source path/hash/ordinal")
    stages = test.get("stages")
    if not isinstance(stages, list) or not stages:
        raise SourceError("test has no ordered stages")
    for index, stage in enumerate(stages):
        stage_identity = stage.get("identity") if isinstance(stage, dict) else None
        if (not isinstance(stage_identity, dict) or stage_identity.get("path") != source_path or
                stage_identity.get("sha256") != actual_source_sha or
                stage_identity.get("ordinal") != ordinal or
                stage_identity.get("stage_ordinal") != index or stage.get("ordinal") != index):
            raise SourceError("stage identity/order mismatch")
    return inventory, test


def _header_pairs(values: dict[str, Any]) -> list[tuple[str, str]]:
    """Materialize go-ftw's ordered headers and deterministic mapping defaults."""
    ordered = values.get("ordered_headers")
    if ordered is not None:
        if not isinstance(ordered, list):
            raise SourceError("ordered_headers must be a list")
        pairs = []
        for item in ordered:
            if not isinstance(item, dict) or set(item) != {"name", "value"}:
                raise SourceError("malformed ordered header tuple")
            pairs.append((item["name"], item["value"]))
    else:
        headers = values.get("headers", {})
        if isinstance(headers, dict):
            # go-ftw 2.3.0 postProcessHeaders sorts map keys before transmission.
            pairs = [(key, headers[key]) for key in sorted(headers)]
        elif isinstance(headers, list):
            pairs = []
            for item in headers:
                if not isinstance(item, (list, tuple)) or len(item) != 2:
                    raise SourceError("malformed ordered header pair")
                pairs.append((item[0], item[1]))
        else:
            raise SourceError("headers must be a map or ordered list")
    if any(not isinstance(key, str) or not isinstance(value, str) for key, value in pairs):
        raise SourceError("HTTP header values must be text")
    return pairs


def _byte_text(value: Any, field: str) -> bytes:
    if not isinstance(value, str):
        raise SourceError(f"{field} must be text")
    return value.encode("utf-8")


def materialize_test(test: dict[str, Any]) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
    """Preserve original inputs and produce explicit engine records plus holds."""
    stages = test["stages"]
    plans = plan_stages([stage.get("input", {}) for stage in stages])
    records: list[dict[str, Any]] = []
    detail: list[dict[str, Any]] = []
    for stage, plan in zip(stages, plans):
        original = stage.get("input")
        if not isinstance(original, dict):
            raise SourceError("stage input is not a mapping")
        holds = ["connection_local_address_is_adapter_metadata"]
        holds.extend(f"unsupported_input:{key}" for key in sorted(set(original) - ALLOWED_INPUTS))
        holds.extend(f"host_unsupported:{name}" for name in plan.unsupported)
        holds.extend(f"host_fault:{name}" for name in plan.faults)
        if plan.response is None:
            holds.append("host_response_unavailable")
        if "encoded_request" in original or "follow_redirect" in original:
            holds.append("go_ftw_encoded_or_redirect_semantics_unavailable")
        if "data" in original and "body" in original:
            holds.append("request_data_and_body_both_present")
        if plan.response is None:
            # Hold the source stage without fabricating a response payload.
            detail.append({"identity": stage["identity"], "source_input": original,
                           "expectation_present": stage.get("expectation_present", False),
                           "expectation": stage.get("expectation"), "dispatch": "held",
                           "hold_reasons": holds, "host_plan": {"response": None,
                               "phases": list(plan.phases), "faults": list(plan.faults),
                               "unsupported": list(plan.unsupported)}})
            continue
        try:
            method = _byte_text(original.get("method", "GET"), "method")
            uri = _byte_text(original.get("uri", "/"), "uri")
            version = _byte_text(original.get("version", "HTTP/1.1"), "version")
            body_value = original.get("data", original.get("body", ""))
            body = _byte_text(body_value, "data/body")
            pairs = _header_pairs(original)
        except SourceError as error:
            holds.append("materialization_error:" + str(error))
            detail.append({"identity": stage["identity"], "source_input": original,
                           "expectation_present": stage.get("expectation_present", False),
                           "expectation": stage.get("expectation"), "dispatch": "held",
                           "hold_reasons": holds, "host_plan": {"status": plan.response.status,
                               "headers": list(plan.response.headers), "body_hex": plan.response.body.hex(),
                               "source": plan.response.source, "phases": list(plan.phases)}})
            continue
        # go-ftw 2.3.0 defaults AutocompleteHeaders=true; AddStandardHeaders
        # appends Connection: close and Content-Length for nonempty/method bodies.
        # go-ftw adds this default before encoding nonempty form data.
        if body and not any(name.lower() == "content-type" for name, _ in pairs):
            pairs.append(("Content-Type", "application/x-www-form-urlencoded"))
        form_data = any(name.lower() == "content-type" and
                        "application/x-www-form-urlencoded" in value.lower() for name, value in pairs)
        if body and form_data:
            try:
                if unquote_plus(body.decode("utf-8")) != body.decode("utf-8"):
                    holds.append("go_ftw_form_data_encoding_changes_body")
            except UnicodeDecodeError:
                holds.append("go_ftw_form_data_encoding_requires_text")
        body_method = method.upper() in {b"POST", b"PUT", b"PATCH", b"DELETE"}
        if not any(name.lower() == "connection" for name, _ in pairs):
            pairs.append(("Connection", "close"))
        if ((body or body_method) and not any(name.lower() == "content-length" for name, _ in pairs)):
            pairs.append(("Content-Length", str(len(body))))
        destination = original.get("dest_addr", "localhost")
        destination_protocol = original.get("protocol", "http")
        if not isinstance(destination, str) or destination not in {"localhost", "127.0.0.1", "::1"}:
            holds.append("destination_not_local_albedo_default")
        if destination_protocol != "http":
            holds.append("non_http_transport_semantics_unavailable")
        # Engine connection metadata must be explicit; these loopback values
        # are a local adapter fixture, not claims about go-ftw's remote peer.
        fields = {
            "method": method, "uri": uri, "protocol": version,
            "remote_addr": b"127.0.0.1", "remote_port": b"12345",
            "server_addr": b"127.0.0.1",
            "server_port": str(original.get("port", 80)).encode("ascii"),
            "headers": pairs, "body": body,
            "response_status": plan.response.status,
            "response_protocol": version,
            "response_headers": list(plan.response.headers),
            "response_body": plan.response.body,
        }
        blocking_holds = [reason for reason in holds
                          if reason != "connection_local_address_is_adapter_metadata"]
        if blocking_holds:
            detail.append({"identity": stage["identity"], "source_input": original,
                           "expectation_present": stage.get("expectation_present", False),
                           "expectation": stage.get("expectation"), "dispatch": "held",
                           "hold_reasons": holds, "host_plan": {"status": plan.response.status,
                               "headers": list(plan.response.headers), "body_hex": plan.response.body.hex(),
                               "source": plan.response.source, "phases": list(plan.phases)}})
            continue
        encoded = {key: [[_byte_text(a, key).hex(), _byte_text(b, key).hex()]
                          for a, b in value] if key in {"headers", "response_headers"}
                   else value if key == "response_status" else value.hex()
                   for key, value in fields.items()}
        records.append({"identity": stage["identity"], "input": encoded,
                        "expectations": stage.get("expectation")})
        detail.append({"identity": stage["identity"], "source_input": original,
                       "expectation_present": stage.get("expectation_present", False),
                       "expectation": stage.get("expectation"), "dispatch": "ready",
                       "hold_reasons": holds, "host_plan": {"status": plan.response.status,
                           "headers": list(plan.response.headers), "body_hex": plan.response.body.hex(),
                           "source": plan.response.source, "phases": list(plan.phases)},
                       "materialized_request": {key: (value.hex() if isinstance(value, bytes) else value)
                           for key, value in fields.items() if key not in {"headers", "response_headers"}},
                       "request_headers": [[key, value] for key, value in pairs],
                       "response_headers": [list(pair) for pair in plan.response.headers]})
    return records, detail


def _expectation_result(expected: Any, present: bool, ids: list[int], host_status: int) -> list[dict[str, Any]]:
    """Score only exact original ID/status assertions; keep every other family held."""
    if not present:
        return [{"predicate": "$output", "result": "held", "reason": "source output missing"}]
    if not isinstance(expected, dict):
        return [{"predicate": "$output", "result": "held", "reason": "output is not a mapping"}]
    results = []
    for family, node in expected.items():
        if family == "status":
            if type(node) is int and 100 <= node <= 599:
                results.append({"predicate": "status", "result": "held",
                                "expected": node, "observed": host_status,
                                "reason": "Albedo source plan is not a received host HTTP response"})
            else:
                results.append({"predicate": "status", "result": "held", "reason": "unsupported status type"})
        elif family == "log" and isinstance(node, dict):
            for name, value in node.items():
                if name not in {"expect_id", "expect_ids", "no_expect_id", "no_expect_ids"}:
                    results.append({"predicate": "log." + str(name), "result": "held",
                                    "reason": "unsupported upstream matcher"})
                    continue
                expected_ids = value if name.endswith("_ids") and isinstance(value, list) else [value]
                if ((name.endswith("_ids") and not isinstance(value, list)) or
                        any(type(item) is not int or item < 0 for item in expected_ids)):
                    results.append({"predicate": "log." + name, "result": "held",
                                    "reason": "malformed/noncanonical ID expectation"})
                    continue
                checks = [(item in ids) == name.startswith("expect") for item in expected_ids]
                results.append({"predicate": "log." + name,
                                "result": "pass" if all(checks) else "fail",
                                "expected": expected_ids, "observed": list(ids), "per_id": checks})
        else:
            results.append({"predicate": str(family), "result": "held",
                            "reason": "unsupported original expectation family"})
    if not results:
        results.append({"predicate": "$output", "result": "held", "reason": "empty expectation"})
    return results


def _summary(outcomes: list[dict[str, Any]]) -> str:
    states = {row["result"] for row in outcomes}
    if "held" in states:
        return "held"
    return "fail" if "fail" in states else "pass"


def run(manifest_path: Path, source_root: Path, source_path: str, ordinal: int,
        rust: Path, native: Path, output: Path, profile: Path) -> dict[str, Any]:
    inventory, test = read_inventory(manifest_path, source_root, source_path, ordinal)
    output.mkdir(parents=True, exist_ok=False)
    manifest_bytes = manifest_path.read_bytes()
    source_bytes = (source_root.resolve(strict=True) / source_path).read_bytes()
    (output / "source-inventory.json").write_bytes(manifest_bytes)
    (output / "original-source.yaml").write_bytes(source_bytes)
    records, details = materialize_test(test)
    if len(records) != len(details) or not records:
        held = {"schema": "crs-original-stage-pair/1",
            "manifest": {"path": str(manifest_path),
                         "sha256": hashlib.sha256(manifest_bytes).hexdigest(),
                         "expected_sha256": INVENTORY_SHA256},
            "source": {"root": str(source_root), "path": source_path,
                       "sha256": test["identity"]["sha256"], "ordinal": ordinal,
                       "test_id": test.get("test_id")},
            "engine_sha": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
            "stage_count": len(test["stages"]), "dispatch": "held_whole_test_no_partial_execution",
            "observations": details,
            "fully_reliable_paired_original_stage_count": 0}
        (output / "original-stage-pair.json").write_text(
            json.dumps(held, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        return held
    for expected, actual in zip(test["stages"], details):
        if expected["identity"] != actual["identity"]:
            raise SourceError("materialized stage identity mismatch")
    raw = (json.dumps(records, separators=(",", ":"), ensure_ascii=False) + "\n").encode()
    input_path = output / "original-records.json"
    input_path.write_bytes(raw)
    pair_dir = output / "pair"
    execute(raw, pair_dir, rust, native, profile)
    pair = json.loads((pair_dir / "report.json").read_text())
    host_status = next((row["host_plan"]["status"] for row in details
                        if row["dispatch"] == "ready"), None)
    producers: dict[str, list[dict[str, Any]]] = {}
    for producer, client in pair["clients"].items():
        if client.get("dispatch") != "observed":
            producers[producer] = []
            continue
        try:
            parsed = parse_stored_snapshots(base64.b64decode(client["stdout"]["base64"], validate=True),
                                            producer, len(records))
            producers[producer] = parsed
        except (KeyError, ValueError, ObservationError) as error:
            producers[producer] = []
            pair.setdefault("observation_faults", []).append({"producer": producer, "reason": str(error)})
    observations = []
    if all(len(producers.get(name, [])) == len(records) for name in ("rust", "native")):
        for index, (detail, rust_row, native_row) in enumerate(zip(
                details, producers["rust"], producers["native"])):
            rust_ids = rust_row["snapshots"][-1]["ids"]
            native_ids = native_row["snapshots"][-1]["ids"]
            predicates = {name: _expectation_result(detail["expectation"],
                detail["expectation_present"], row["snapshots"][-1]["ids"], host_status)
                for name, row in (("rust", rust_row), ("native", native_row))}
            holds = list(detail["hold_reasons"])
            if pair["records"][index].get("dispatch") != "observed":
                holds.append("paired_client_or_load_receipt_incomplete")
            if not pair.get("source_snapshot_unchanged"):
                holds.append("loaded_source_snapshot_changed")
            if not pair.get("full_crs_graph_selected"):
                holds.append("complete_crs_profile_not_selected")
            if pair.get("rust_read_receipts", {}).get("status") != "observed":
                holds.append("rust_crs_read_receipts_unavailable")
            if pair.get("native_read_receipts", "").startswith("held"):
                holds.append("native_crs_read_receipts_unavailable")
            holds.append("host_connector_response_header_materialization_unverified")
            holds.append("crs_commit_provenance_not_cryptographically_bound")
            if not rust_row["snapshots"][-1]["ids"] == native_row["snapshots"][-1]["ids"]:
                holds.append("stored_rule_message_id_sequences_differ")
            comparisons = ["ordered_stored_rule_message_ids"]
            observations.append({"identity": detail["identity"], "stage_index": index,
                "source_input": detail["source_input"], "host_plan": detail["host_plan"],
                "rust": {"phase_returns": rust_row["phases"], "stored_messages": rust_row["snapshots"]},
                "native": {"phase_returns": native_row["phases"], "stored_messages": native_row["snapshots"]},
                "original_assertions": {name: {"predicates": result,
                    "outcome": _summary(result)} for name, result in predicates.items()},
                "paired_stored_ids_equal": rust_ids == native_ids,
                "comparison_scope": comparisons,
                "compatibility": "held" if holds else "partial_observed",
                "holds": holds})
    else:
        observations = [{"identity": detail["identity"], "source_input": detail["source_input"],
                         "dispatch": "executed_but_observation_unavailable",
                         "holds": detail["hold_reasons"] + ["complete stored-channel trace unavailable"]}
                        for detail in details]
    result = {"schema": "crs-original-stage-pair/1",
        "manifest": {"path": str(manifest_path), "sha256": hashlib.sha256(manifest_bytes).hexdigest(),
                     "expected_sha256": INVENTORY_SHA256},
        "source": {"root": str(source_root), "path": source_path,
                   "sha256": test["identity"]["sha256"], "ordinal": ordinal,
                   "test_id": test.get("test_id")},
        "engine_sha": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
        "profile": {"path": str(profile), "sha256": hashlib.sha256(profile.read_bytes()).hexdigest()},
        "pair_report_path": str(pair_dir / "report.json"),
        "phase_policy": "explicit_execution host client; six phases per transaction",
        "expectation_policy": "original decoded predicates; stored ordered message snapshots only; callbacks excluded",
        "observations": observations,
        "stage_count": len(test["stages"]),
        "paired_actual_stage_count": sum(row.get("rust") is not None and row.get("native") is not None
                                          for row in observations),
        "fully_reliable_paired_original_stage_count": sum(row.get("compatibility") == "compatible"
                                                          for row in observations),
        "source_provenance": {"declared_commit": "af4996c059bb1bdfc269f685b5c816d33027f242",
            "status": "held", "reason": "installed source tree has no .git or pinned CRS archive; profile and SHA256SUMS corroborate but do not bind tree to commit"},
        "pair_report": pair}
    report_path = output / "original-stage-pair.json"
    report_path.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return result


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("source_root", type=Path)
    parser.add_argument("source_path")
    parser.add_argument("ordinal", type=int)
    parser.add_argument("output", type=Path)
    parser.add_argument("--rust", required=True, type=Path)
    parser.add_argument("--native", required=True, type=Path)
    parser.add_argument("--profile", type=Path, default=Path("verification/crs_offline/fixed-startup-profile.conf"))
    args = parser.parse_args()
    result = run(args.manifest, args.source_root, args.source_path, args.ordinal,
                 args.rust, args.native, args.output, args.profile)
    print(json.dumps({"output": str(args.output / "original-stage-pair.json"),
                      "source": result["source"],
                      "stage_count": result["stage_count"],
                      "paired_actual_stage_count": result["paired_actual_stage_count"],
                      "fully_reliable_paired_original_stage_count":
                          result["fully_reliable_paired_original_stage_count"]}, indent=2))


if __name__ == "__main__":
    main()
