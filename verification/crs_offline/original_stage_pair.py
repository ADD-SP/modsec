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
from types import MappingProxyType, SimpleNamespace
from collections.abc import Mapping
from typing import Any
from urllib.parse import unquote_plus

from explicit_execution import execute
from engine_stage import assess_stage_output, encode_stage_records
from host_response import plan_stages
from host_request import map_request
from host_response_materialization import materialize_response
from stored_observations import ObservationError, parse_stored_snapshots
from source_provenance import inspect as inspect_source_provenance


INVENTORY_SHA256 = "ae9579df1f8dcca89f00e22bdc229be0c166b83bb51d396c896d7dbbd2ca8391"
DISPUTED_IDENTITIES_SHA256 = "1f8190db0591643c517f72b937c6315f916510a0c72d1a6da231b176b68703da"
HOST_REFERENCE_FILES = (
    "/opt/crs-reference/src/go-ftw-2.3.0/test/defaults.go",
    "/opt/crs-reference/src/go-ftw-2.3.0/test/types.go",
    "/opt/crs-reference/src/go-ftw-2.3.0/ftwhttp/request.go",
    "/opt/crs-reference/src/albedo-0.3.0/server/server.go",
    "/opt/crs-reference/src/connector/src/ngx_http_modsecurity_pre_access.c",
    "/opt/crs-reference/src/connector/src/ngx_http_modsecurity_header_filter.c",
    "/opt/crs-reference/src/connector/src/ngx_http_modsecurity_body_filter.c",
)
ALLOWED_INPUTS = {
    "method", "uri", "version", "protocol", "dest_addr", "port", "headers",
    "ordered_headers", "data", "body", "response_status", "response_headers",
    "response_body", "response_data",
}


class SourceError(ValueError):
    """Invalid inventory, source binding, or stage input."""


_SNAPSHOT_ATTESTATION = object()


def _freeze(value: Any) -> Any:
    """Detach JSON trees once; no mutable backing references escape."""
    if isinstance(value, dict):
        return MappingProxyType({_freeze(key): _freeze(item) for key, item in value.items()})
    if isinstance(value, list):
        return tuple(_freeze(item) for item in value)
    if type(value) in (str, int, float, bool, type(None)):
        return value
    # The current parser tree is not JSON-decoded. Fail closed rather than
    # retaining a mutable YAML-specific value (e.g. a tagged set) by reference.
    raise SourceError(f"non-JSON value in inventory snapshot: {type(value).__name__}")


def _thaw(value: Any) -> Any:
    """Materialize only the selected test for existing execution interfaces."""
    if isinstance(value, Mapping):
        return {key: _thaw(item) for key, item in value.items()}
    if isinstance(value, tuple):
        return [_thaw(item) for item in value]
    return value


def _file_version(path: Path) -> tuple[int, ...]:
    stat = path.stat()
    return (stat.st_dev, stat.st_ino, stat.st_size, stat.st_mtime_ns, stat.st_ctime_ns)


class InventorySnapshot:
    """One immutable, detached inventory version for a bounded local batch.

    Whole-tree parse/validation and freezing happen once. Selection uses an
    indexed file lookup and checks only selected source bytes/identities, plus
    constant-size manifest/quarantine version guards. New batches (including
    separately invoked shards) must construct a new snapshot. This is an
    in-process data boundary, not a sandbox against Python reflection or an
    actor able to forge filesystem metadata. Unselected disk changes cannot
    alter frozen rows; they are rejected when selected or at the next batch.
    Profiles/receipts remain independently byte-validated by run/run_batch.
    """
    __slots__ = ("inventory", "current_rows", "manifest_sha256", "manifest_bytes",
                 "root", "_attestation", "_sealed", "_files", "_manifest_path",
                 "_manifest_version", "_quarantine_path", "_quarantine_version",
                 "_quarantined")

    def __setattr__(self, name: str, value: Any) -> None:
        if getattr(self, "_sealed", False):
            raise AttributeError("InventorySnapshot is immutable")
        object.__setattr__(self, name, value)

    def __delattr__(self, name: str) -> None:
        raise AttributeError("InventorySnapshot is immutable")

    def _check_version(self, path: Path | None = None) -> None:
        if getattr(self, "_attestation", None) is not _SNAPSHOT_ATTESTATION:
            raise SourceError("inventory snapshot is not validated")
        try:
            if ((path is not None and path.absolute() != self._manifest_path)
                    or _file_version(self._manifest_path) != self._manifest_version
                    or _file_version(self._quarantine_path) != self._quarantine_version):
                raise SourceError("inventory snapshot is stale for manifest/quarantine")
        except OSError as error:
            raise SourceError("inventory snapshot version input unavailable") from error

    def __init__(self, path: Path, source_root: Path,
                 expected_sha256: str = INVENTORY_SHA256):
        version = _file_version(path)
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
        try:
            from inventory import inventory as generate_inventory
            current = generate_inventory(source_root)
        except (OSError, ValueError) as error:
            raise SourceError("could not regenerate complete source inventory") from error
        old_rows = inventory.get("files", [])
        historical = {r.get("path"): r for r in old_rows if isinstance(r, dict)}
        fresh_rows = current.get("files", [])
        fresh = {r.get("path"): r for r in fresh_rows if isinstance(r, dict)}
        if len(historical) != len(old_rows) or historical.keys() != fresh.keys():
            raise SourceError("historical inventory file set differs from current official fixture tree")
        for name, old in historical.items():
            new = fresh[name]
            if old.get("sha256") != new.get("sha256"):
                raise SourceError(f"official fixture bytes changed since pinned inventory: {name}")
            ot, nt = old.get("tests"), new.get("tests")
            if not isinstance(ot, list) or not isinstance(nt, list) or len(ot) != len(nt):
                raise SourceError(f"test identity count changed since pinned inventory: {name}")
            for a, b in zip(ot, nt):
                if (a.get("identity") != b.get("identity") or a.get("test_id") != b.get("test_id") or
                        len(a.get("stages", [])) != len(b.get("stages", []))):
                    raise SourceError(f"test/stage identities changed since pinned inventory: {name}")
                for x, y in zip(a["stages"], b["stages"]):
                    if (x.get("identity") != y.get("identity") or
                            x.get("expectation_present") != y.get("expectation_present") or
                            x.get("expectation") != y.get("expectation")):
                        raise SourceError(f"stage identity/expectation changed since pinned inventory: {name}")
        quarantine_path = Path(__file__).with_name("disputed_inventory_identities.json")
        quarantine_version = _file_version(quarantine_path)
        quarantine_bytes = quarantine_path.read_bytes()
        if hashlib.sha256(quarantine_bytes).hexdigest() != DISPUTED_IDENTITIES_SHA256:
            raise SourceError("disputed identity quarantine manifest digest mismatch")
        quarantine = json.loads(quarantine_bytes)
        self._quarantined = frozenset(
            (item["path"], item["ordinal"], item["sha256"], item["stage_ordinal"])
            for item in quarantine["identities"])
        self.inventory, self.current_rows = _freeze(inventory), _freeze(fresh)
        self._files = MappingProxyType({row["path"]: row for row in self.inventory["files"]})
        self.manifest_sha256, self.root = digest, source_root
        self.manifest_bytes = raw
        self._manifest_path, self._manifest_version = path.absolute(), version
        self._quarantine_path = quarantine_path
        self._quarantine_version = quarantine_version
        self._attestation = _SNAPSHOT_ATTESTATION
        self._check_version(path)
        self._sealed = True

    def select(self, source_root: Path, source_path: str, ordinal: int) -> tuple[Mapping[str, Any], dict[str, Any]]:
        self._check_version()
        if source_root != self.root:
            raise SourceError("inventory snapshot source root changed")
        return _select_snapshot(self, source_root, source_path, ordinal)


def _unique(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise SourceError("duplicate JSON key: " + key)
        result[key] = value
    return result


def read_inventory(path: Path, source_root: Path, source_path: str,
                   ordinal: int, expected_sha256: str | None = None,
                   snapshot: InventorySnapshot | None = None) -> tuple[Mapping[str, Any], dict[str, Any]]:
    """Bind one test by path/hash/ordinal and verify the original YAML bytes."""
    if snapshot is None:
        snapshot = InventorySnapshot(path, source_root,
                                     INVENTORY_SHA256 if expected_sha256 is None else expected_sha256)
    elif (getattr(snapshot, "_attestation", None) is not _SNAPSHOT_ATTESTATION
          or snapshot.root != source_root
          or (expected_sha256 is not None and snapshot.manifest_sha256 != expected_sha256)):
        raise SourceError("inventory snapshot is stale for manifest/root")
    else:
        snapshot._check_version(path)
    return snapshot.select(source_root, source_path, ordinal)


def _select_snapshot(snapshot: InventorySnapshot, source_root: Path, source_path: str,
                     ordinal: int) -> tuple[Mapping[str, Any], dict[str, Any]]:
    inventory = snapshot.inventory
    current_rows = snapshot.current_rows
    # Bind the historical inventory to the current official fixture tree. The
    # parser's current output may differ from the pinned original inventory;
    # compare identities and expectations globally, but allow execution only
    # for selected stages whose original input is byte-for-byte unchanged.
    file_row = snapshot._files.get(source_path)
    if file_row is None or file_row.get("status") != "parsed":
        raise SourceError("source path is absent, ambiguous, or not parsed in inventory")
    root = source_root.resolve(strict=True)
    fixture = (root / source_path).resolve(strict=True)
    if root not in fixture.parents or not fixture.is_file():
        raise SourceError("source path escapes the authorized fixture root")
    actual_source_sha = hashlib.sha256(fixture.read_bytes()).hexdigest()
    if actual_source_sha != file_row.get("sha256"):
        raise SourceError("original source bytes do not match inventory SHA-256")
    tests = file_row.get("tests")
    if not isinstance(tests, tuple) or type(ordinal) is not int or ordinal < 0 or ordinal >= len(tests):
        raise SourceError("test ordinal is outside the source inventory")
    test = tests[ordinal]
    identity = test.get("identity") if isinstance(test, Mapping) else None
    if (not isinstance(identity, Mapping) or identity.get("path") != source_path or
            identity.get("sha256") != actual_source_sha or identity.get("ordinal") != ordinal):
        raise SourceError("test identity does not bind to source path/hash/ordinal")
    stages = test.get("stages")
    if not isinstance(stages, tuple) or not stages:
        raise SourceError("test has no ordered stages")
    for index, stage in enumerate(stages):
        stage_identity = stage.get("identity") if isinstance(stage, Mapping) else None
        if (not isinstance(stage_identity, Mapping) or stage_identity.get("path") != source_path or
                stage_identity.get("sha256") != actual_source_sha or
                stage_identity.get("ordinal") != ordinal or
                stage_identity.get("stage_ordinal") != index or stage.get("ordinal") != index):
            raise SourceError("stage identity/order mismatch")
        if (source_path, ordinal, actual_source_sha, index) in snapshot._quarantined:
            raise SourceError(f"historically disputed input remains quarantined: {source_path} test {ordinal} stage {index}")
        fresh_file = current_rows.get(source_path)
        if fresh_file is None:
            raise SourceError("selected source absent from validated current inventory")
        fresh_stage = fresh_file["tests"][ordinal]["stages"][index]
        if stage.get("input") != fresh_stage.get("input"):
            raise SourceError(f"stage input differs from current parser output; quarantined: {source_path} test {ordinal} stage {index}")
    return inventory, _thaw(test)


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


def materialize_test(test: dict[str, Any]) -> tuple[list[dict[str, Any]], list[dict[str, Any]], bytes, Any]:
    """Preserve original inputs and produce explicit engine records plus holds."""
    stages = test["stages"]
    plans = plan_stages([stage.get("input", {}) for stage in stages])
    records: list[dict[str, Any]] = []
    detail: list[dict[str, Any]] = []
    bridge_stages = []
    for stage, plan in zip(stages, plans):
        response = materialize_response(stage.get("input", {}))
        original = stage.get("input")
        if not isinstance(original, dict):
            raise SourceError("stage input is not a mapping")
        setup_metadata = ["connection_local_address_is_adapter_metadata"]
        holds = []
        holds.extend(f"unsupported_input:{key}" for key in sorted(set(original) - ALLOWED_INPUTS))
        holds.extend(f"host_unsupported:{name}" for name in plan.unsupported)
        holds.extend(f"host_fault:{name}" for name in plan.faults)
        holds.extend(f"response_error:{name}" for name in response.errors)
        # A locally planned upstream response is not a received host response.
        # Generated/normalized response headers and wire framing may change the
        # inputs observed by RESPONSE_HEADERS/RESPONSE_BODY, so they must gate
        # paired execution rather than merely decorate the report.
        prerequisite_unavailable = len(stages) > 1 and stage["ordinal"] > 0
        response_prefix = bool(response.status is None or response.unsupported or response.errors)
        if prerequisite_unavailable:
            holds.append("prior_stage_host_response_and_session_state_unavailable")
        holds.extend(f"response_materialization_unsupported:{name}"
                     for name in response.unsupported)
        if response.status is None:
            holds.append("host_response_unavailable")
        if "encoded_request" in original or "follow_redirect" in original:
            holds.append("go_ftw_encoded_or_redirect_semantics_unavailable")
        if "data" in original and "body" in original:
            holds.append("request_data_and_body_both_present")
        # A request prefix is a real engine transaction through request phases.
        # It deliberately carries no response fields and cannot satisfy a full
        # stage/host-response assertion.
        try:
            request = map_request(original)
            method, uri, version, body = (request.method.encode(), request.uri.encode(),
                                          request.version.encode(), request.body)
            pairs = list(request.wire_headers)
        except (SourceError, ValueError) as error:
            holds.append("materialization_error:" + str(error))
            detail.append({"identity": stage["identity"], "source_input": original,
                           "expectation_present": stage.get("expectation_present", False),
                           "expectation": stage.get("expectation"), "dispatch": "held",
                           "hold_reasons": holds, "setup_metadata": setup_metadata,
                           "host_plan": {"status": response.status,
                               "headers": list(response.headers or ()), "body_hex": (response.body or b"").hex(),
                               "source": response.source, "phases": list(plan.phases),
                               "materialization_unsupported": list(response.unsupported),
                               "materialization_errors": list(response.errors)}})
            continue
        # go-ftw 2.3.0 defaults AutocompleteHeaders=true; AddStandardHeaders
        # appends Connection: close and Content-Length for nonempty/method bodies.
        # go-ftw adds this default before encoding nonempty form data.
        form_data = any(name.lower() == "content-type" and
                        "application/x-www-form-urlencoded" in value.lower() for name, value in pairs)
        if body and form_data:
            try:
                if unquote_plus(body.decode("utf-8")) != body.decode("utf-8"):
                    holds.append("go_ftw_form_data_encoding_changes_body")
            except UnicodeDecodeError:
                holds.append("go_ftw_form_data_encoding_requires_text")
        body_method = method.upper() in {b"POST", b"PUT", b"PATCH", b"DELETE"}
        destination = request.dest_addr
        destination_protocol = request.protocol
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
            "server_port": str(request.port).encode("ascii"),
            "headers": pairs, "body": body,
            "response_status": response.status,
            "response_protocol": version,
            "response_headers": list(response.headers or ()),
            "response_body": response.body,
        }
        blocking_holds = holds
        # A later stage depends on prior host/session state. A request-only
        # replay cannot reproduce that state, even if its own request is known.
        request_prefix = response_prefix and not prerequisite_unavailable
        execution_holds = [h for h in blocking_holds if h.startswith(("unsupported_input:", "host_unsupported:", "host_fault:", "response_error:", "go_ftw_", "request_data_", "materialization_error:", "destination_", "non_http_", "prior_stage_host_response_and_session_state_unavailable"))]
        if execution_holds:
            detail.append({"identity": stage["identity"], "source_input": original,
                           "expectation_present": stage.get("expectation_present", False),
                           "expectation": stage.get("expectation"), "dispatch": "held",
                           "hold_reasons": holds, "setup_metadata": setup_metadata,
                           "host_plan": {"status": response.status,
                               "headers": list(response.headers or ()), "body_hex": (response.body or b"").hex(),
                               "source": response.source, "phases": list(plan.phases),
                               "materialization_unsupported": list(response.unsupported),
                               "materialization_errors": list(response.errors)}})
            continue
        encoded = {key: [[_byte_text(a, key).hex(), _byte_text(b, key).hex()]
                          for a, b in value] if key in {"headers", "response_headers"}
                   else value if key == "response_status" else value.hex()
                   for key, value in fields.items() if not request_prefix or key not in
                   {"response_status", "response_protocol", "response_headers", "response_body"}}
        bridge_input = {
            "method": method.decode("utf-8"), "uri": uri.decode("utf-8"),
            "version": version.decode("utf-8"),
            "headers": [[key, value] for key, value in pairs],
            "body": body.decode("utf-8"), "response_status": response.status,
            "response_headers": [list(pair) for pair in (response.headers or ())],
            "response_body": (response.body or b"").decode("utf-8"),
        }
        if not request_prefix:
            bridge_stages.append(SimpleNamespace(index=len(bridge_stages), input=bridge_input,
            predictions=stage.get("expectation"),
            predictions_present=stage.get("expectation_present", False)))
        records.append({"identity": stage["identity"], "input": encoded, "request_prefix": request_prefix,
                        "expectations": stage.get("expectation")})
        detail.append({"identity": stage["identity"], "source_input": original,
                       "expectation_present": stage.get("expectation_present", False),
                       "expectation": stage.get("expectation"), "dispatch": "partial_request_prefix" if request_prefix else "ready",
                       "setup_metadata": setup_metadata,
                       "request_derivation": {"source_fields_present": sorted(request.present),
                           "header_sources": list(request.header_sources),
                           "headers_are_generated_request_facts": True,
                           "connection_facts": {"destination": request.dest_addr,
                               "protocol": request.protocol, "port": request.port}},
                       "hold_reasons": holds, "host_plan": {"status": response.status,
                           "headers": list(response.headers or ()), "body_hex": (response.body or b"").hex(),
                           "source": response.source, "phases": list(plan.phases),
                           "materialization_unsupported": list(response.unsupported),
                           "materialization_errors": list(response.errors)},
                       "materialized_request": {key: (value.hex() if isinstance(value, bytes) else value)
                           for key, value in fields.items() if key not in {"headers", "response_headers"}},
                       "request_headers": [[key, value] for key, value in pairs],
                       "response_headers": [list(pair) for pair in (response.headers or ())]})
    if len(bridge_stages) != len(stages):
        bridge_case = None
        stage_wire = b""
    else:
        bridge_case = SimpleNamespace(stages=bridge_stages)
        bridge_wire, unsupported = encode_stage_records(b"", bridge_case)
        for index, row in enumerate(detail):
            row["engine_stage_unsupported"] = [value for value in unsupported
                                               if value.startswith(f"stage_{index}:")]
        stage_wire = b"\n".join(line for line in bridge_wire.splitlines()
                                  if not line.startswith(b"RULES\t")) + b"\n"
    return records, detail, stage_wire, bridge_case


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
        rust: Path, native: Path, output: Path, profile: Path,
        stage_runner: Path, host_receipt: Path | None = None, *,
        _validated_snapshot: InventorySnapshot | None = None) -> dict[str, Any]:
    receipt_evidence = None
    if host_receipt is not None:
        # Bind the stage-pair evidence to the same validated effective profile
        # used by actual_batch. A path alone is not a host receipt.
        try:
            raw_receipt = host_receipt.read_bytes()
            receipt = json.loads(raw_receipt)
        except (OSError, UnicodeDecodeError, json.JSONDecodeError) as error:
            raise SourceError(f"host receipt is absent or invalid: {error}") from error
        if (not isinstance(receipt, dict) or receipt.get("status") != "materialized"
                or receipt.get("effective_profile_path") != str(profile.resolve())
                or receipt.get("effective_profile_sha256") != hashlib.sha256(profile.read_bytes()).hexdigest()):
            raise SourceError("host receipt is stale or unrelated to the effective profile")
        receipt_evidence = {"sha256": hashlib.sha256(raw_receipt).hexdigest(),
                            "effective_profile_sha256": receipt["effective_profile_sha256"],
                            "tree_fingerprint": receipt.get("tree_fingerprint")}
    # Only a validated, immutable in-process snapshot authorizes reuse. A
    # standalone invocation constructs and validates the complete tree here.
    inventory, test = read_inventory(manifest_path, source_root, source_path, ordinal,
                                     snapshot=_validated_snapshot)
    output.mkdir(parents=True, exist_ok=False)
    manifest_bytes = (_validated_snapshot.manifest_bytes if _validated_snapshot is not None
                      else manifest_path.read_bytes())
    manifest_digest = (_validated_snapshot.manifest_sha256 if _validated_snapshot is not None
                       else hashlib.sha256(manifest_bytes).hexdigest())
    source_bytes = (source_root.resolve(strict=True) / source_path).read_bytes()
    if _validated_snapshot is None:
        (output / "source-inventory.json").write_bytes(manifest_bytes)
    # Batch records reference the batch-level archive, never duplicate the inventory.
    (output / "original-source.yaml").write_bytes(source_bytes)
    records, details, stage_wire, bridge_case = materialize_test(test)
    # The inventory is rooted at CRS tests/regression/tests, whereas archive
    # provenance must fingerprint the complete pinned CRS export tree.
    provenance_root = (source_root.parents[2]
                       if len(source_root.parents) >= 3
                       and (source_root.parents[2] / "rules").is_dir()
                       else source_root)
    try:
        source_provenance = inspect_source_provenance(provenance_root)
    except (OSError, ValueError) as error:
        source_provenance = {"status": "held_source_unavailable", "reason": str(error),
                             "authorized_path": str(source_root)}
    if len(records) != len(details) or not records:
        held = {"schema": "crs-original-stage-pair/1",
            "manifest": {"path": str(manifest_path),
                         "sha256": manifest_digest,
                         "expected_sha256": INVENTORY_SHA256},
            "source": {"root": str(source_root), "path": source_path,
                       "sha256": test["identity"]["sha256"], "ordinal": ordinal,
                       "test_id": test.get("test_id")},
            "engine_sha": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
            "stage_count": len(test["stages"]), "dispatch": "held_whole_test_no_partial_execution",
            "observations": details,
            "paired_actual_stage_count": 0,
            "fully_observed_original_stage_count": 0,
            "fully_reliable_paired_original_stage_count": 0,
            # Receipts bind configuration provenance only. In particular, a
            # materialized profile is not evidence of a live host transaction.
            "host_receipt": receipt_evidence,
            "effective_host_claim": False}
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
    try:
        if not bridge_case:
            raise RuntimeError("request-prefix records do not include response-phase engine-stage replay")
        stage_process = subprocess.run([str(stage_runner.resolve()), "--stage", "--file-profile",
                                        str(profile.resolve()), "--ftw-host"], input=stage_wire,
                                       capture_output=True, timeout=180, check=False)
        stage_stdout, stage_stderr, stage_code = stage_process.stdout, stage_process.stderr, stage_process.returncode
        stage_assessment = assess_stage_output(bridge_case, stage_stdout, ftw_host=True)
        stage_state = "observed" if stage_code == 0 and stage_assessment.get("complete") else "held_incomplete"
    except (OSError, subprocess.TimeoutExpired, RuntimeError) as error:
        stage_stdout, stage_stderr, stage_code = b"", str(error).encode(), None
        stage_assessment = {"complete": False, "problems": [str(error)], "stored_log_ids": {}}
        stage_state = "held_launch_or_timeout"
    (pair_dir / "rust-stage.stdout").write_bytes(stage_stdout)
    (pair_dir / "rust-stage.stderr").write_bytes(stage_stderr)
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
            is_prefix = bool(pair["records"][index].get("request_prefix"))
            rust_ids = rust_row["snapshots"][-1]["ids"]
            native_ids = native_row["snapshots"][-1]["ids"]
            predicates = {name: _expectation_result(detail["expectation"],
                detail["expectation_present"], row["snapshots"][-1]["ids"], host_status)
                for name, row in (("rust", rust_row), ("native", native_row))}
            if is_prefix:
                predicates = {name: [{"predicate": "$output", "result": "held",
                    "reason": "request-prefix execution does not complete the original response/logging stages",
                    "observed_request_prefix_ids": row["snapshots"][-1]["ids"]}]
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
            stage_bridge_ids = stage_assessment.get("stored_log_ids", {}).get(index)
            if stage_state != "observed" or stage_bridge_ids is None:
                holds.append("engine_stage_file_profile_observation_unavailable")
            elif stage_bridge_ids != rust_ids:
                holds.append("engine_stage_and_explicit_rust_stored_ids_differ")
            # These are independent evidence gates, not blanket labels: clear
            # only when the report carries attributable evidence for the claim.
            host_evidence = pair.get("host_response_evidence", {}).get(str(index))
            if not isinstance(host_evidence, dict) or host_evidence.get("status") != "verified":
                holds.append("host_connector_response_header_materialization_unverified")
            provenance_verified = (
                (source_provenance.get("git_verified") is True
                 or source_provenance.get("archive_manifest_verified") is True)
                and source_provenance.get("deterministic_tree_sha256")
                and source_provenance.get("manifest_file_count", 0) > 0)
            if not provenance_verified:
                holds.append("crs_source_tree_provenance_unverified")
            # The paired runner reports source identity per execution record;
            # there is no top-level ``source`` object. Bind the materialized
            # stage to that record rather than consulting a nonexistent field.
            pair_identity = pair["records"][index].get("identity", {})
            if (detail["identity"].get("sha256") != pair_identity.get("sha256")
                    or detail["identity"].get("path") != pair_identity.get("path")
                    or detail["identity"].get("ordinal") != pair_identity.get("ordinal")
                    or detail["identity"].get("stage_ordinal") != pair_identity.get("stage_ordinal")):
                holds.append("selected_original_file_identity_not_bound_to_pair")
            comparisons = (["request-prefix phase returns and ordered stored messages"]
                           if is_prefix else
                           ["engine_stage_vs_explicit_rust_ordered_ids",
                            "all_six_phase_returns", "ordered_stored_rule_message_snapshots"])
            observable_equal = (stage_bridge_ids == rust_ids
                                and rust_row["phases"] == native_row["phases"]
                                and rust_row["snapshots"] == native_row["snapshots"])
            assertion_rows = [item for side in predicates.values() for item in side]
            assertion_complete = bool(assertion_rows) and all(item.get("result") in {"pass", "fail"} for item in assertion_rows)
            identity_complete = (detail["identity"].get("path") == pair["records"][index].get("source_path", detail["identity"].get("path"))
                                 and detail["identity"].get("ordinal") == ordinal
                                 and detail["identity"].get("stage_ordinal") == index)
            evidence_complete = (identity_complete and assertion_complete and not holds and len(rust_row["phases"]) == 6
                                 and len(native_row["phases"]) == 6
                                 and len(rust_row["snapshots"]) == 6 and len(native_row["snapshots"]) == 6
                                 and pair["records"][index].get("dispatch") == "observed")
            same = rust_ids == native_ids
            compatibility = ("held" if holds or not evidence_complete else
                             "compatible" if observable_equal else "disagreement")
            observations.append({"identity": detail["identity"], "stage_index": index,
                "dispatch": "partial_request_prefix" if is_prefix else "observed",
                "observation_completeness": "partial_request_prefix" if is_prefix else "complete",
                "source_input": detail["source_input"], "host_plan": detail["host_plan"],
                "rust": {"phase_returns": rust_row["phases"], "stored_messages": rust_row["snapshots"]},
                "native": {"phase_returns": native_row["phases"], "stored_messages": native_row["snapshots"]},
                "engine_stage_file_profile": {"status": stage_state,
                    "stored_log_ids": stage_bridge_ids,
                    "source_tree_provenance": source_provenance,
                    "source_file_identity": detail["identity"],
                    "ordered_phase_outcomes": [row for row in stage_assessment.get("ordered_phase_outcomes", [])
                                                if row.get("stage_index") == index]},
                "source_tree_provenance": source_provenance,
                "source_file_identity": detail["identity"],
                "original_assertions": {name: {"predicates": result,
                    "outcome": _summary(result)} for name, result in predicates.items()},
                "paired_stored_ids_equal": same,
                "observable_results_equal": observable_equal,
                "assertions_complete": assertion_complete,
                "evidence_complete": evidence_complete,
                "comparison_scope": comparisons,
                "compatibility": compatibility,
                "holds": holds})
    else:
        observations = [{"identity": detail["identity"], "source_input": detail["source_input"],
                         "source_tree_provenance": source_provenance,
                         "source_file_identity": detail["identity"],
                         "dispatch": "executed_but_observation_unavailable",
                         "holds": detail["hold_reasons"] + ["complete stored-channel trace unavailable"]}
                        for detail in details]
    crs_root = source_root.parents[2] if source_root.parts[-3:] == ("tests", "regression", "tests") else source_root
    result = {"schema": "crs-original-stage-pair/1",
        "manifest": {"path": str(manifest_path), "sha256": manifest_digest,
                     "expected_sha256": INVENTORY_SHA256},
        "source": {"root": str(source_root), "path": source_path,
                   "sha256": test["identity"]["sha256"], "ordinal": ordinal,
                   "test_id": test.get("test_id")},
        "engine_sha": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
        "profile": {"path": str(profile), "sha256": hashlib.sha256(profile.read_bytes()).hexdigest()},
        "host_reference_sources": [{"path": path,
            "sha256": hashlib.sha256(Path(path).read_bytes()).hexdigest()} for path in HOST_REFERENCE_FILES],
        "pair_report_path": str(pair_dir / "report.json"),
        "phase_policy": "explicit_execution host client; six phases per transaction; separate engine_stage --ftw-host path follows pinned nginx request-body call for empty bodies",
        "expectation_policy": "original decoded predicates; stored ordered message snapshots only; callbacks excluded",
        "engine_stage": {"runner": str(stage_runner), "returncode": stage_code,
            "status": stage_state, "stdout_base64": base64.b64encode(stage_stdout).decode("ascii"),
            "stderr_base64": base64.b64encode(stage_stderr).decode("ascii"),
            "stage_wire_sha256": hashlib.sha256(stage_wire).hexdigest(),
            "assessment": stage_assessment,
            "unsupported": [row.get("engine_stage_unsupported", []) for row in details]},
        "observations": observations,
        "stage_count": len(test["stages"]),
        "paired_actual_stage_count": sum(row.get("rust") is not None and row.get("native") is not None
                                          for row in observations),
        "partial_request_prefix_stage_count": sum(
            row.get("observation_completeness") == "partial_request_prefix"
            for row in observations),
        "fully_reliable_paired_original_stage_count": sum(row.get("evidence_complete") is True
                                                          for row in observations),
        "fully_observed_original_stage_count": sum(row.get("evidence_complete") is True
                                                   for row in observations),
        "source_provenance": source_provenance,
        "host_receipt": receipt_evidence,
        "source_identity": {"path": source_path, "sha256": test["identity"]["sha256"],
                            "ordinal": ordinal, "stage_count": len(test["stages"])},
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
    parser.add_argument("--stage-runner", type=Path, default=Path("target/debug/modsec-unit-replay"),
                        help="built modsec-unit-replay binary for --file-profile stage execution")
    parser.add_argument("--profile", type=Path, default=Path("verification/crs_offline/fixed-startup-profile.conf"))
    parser.add_argument("--host-receipt", type=Path,
                        help="validated host-profile receipt passed through by actual_batch")
    args = parser.parse_args()
    result = run(args.manifest, args.source_root, args.source_path, args.ordinal,
                 args.rust, args.native, args.output, args.profile, args.stage_runner,
                 args.host_receipt)
    print(json.dumps({"output": str(args.output / "original-stage-pair.json"),
                      "source": result["source"],
                      "stage_count": result["stage_count"],
                      "paired_actual_stage_count": result["paired_actual_stage_count"],
                      "fully_reliable_paired_original_stage_count":
                          result["fully_reliable_paired_original_stage_count"]}, indent=2))


if __name__ == "__main__":
    main()
