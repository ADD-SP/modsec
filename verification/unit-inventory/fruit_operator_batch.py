"""Run the bounded fruit discovery batch through real component producers."""
import hashlib
import base64
import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fruit_batch_ledger
import paired_report
import run_reference
import extract


def _verify_discovery_sources(discovery, sources):
    """Reject missing or changed admitted files before accepting any measurement."""
    expected = {record.get("path"): record for record in discovery.get("files", [])
                if isinstance(record, dict) and record.get("status") == "discovered"}
    if set(expected) != set(sources):
        raise ValueError("discovery file inventory does not match admitted source bytes")
    for path, record in sources.items():
        source = Path(discovery["source_root"]) / path
        try:
            current = source.read_bytes()
        except OSError as error:
            raise ValueError(f"discovery source is unavailable: {path}") from error
        digest = hashlib.sha256(current).hexdigest()
        if current != record["bytes"] or digest != record["sha256"]:
            raise ValueError(f"discovery source changed during measurement: {path}")
        file_record = expected[path]
        if file_record.get("sha256") != digest:
            raise ValueError(f"discovery digest does not bind admitted source: {path}")


def _verify_case_bindings(discovery, sources, bindings, include_paths=None):
    """Re-discover from admitted bytes and reject altered/missing case bindings."""
    rows, _, fresh = extract.extract(Path(discovery["source_root"]),
                                     discovery.get("source_revision"), include_paths)
    if fresh.get("files") != discovery.get("files"):
        raise ValueError("discovery declaration ledger changed during measurement")
    expected = {(row["category"], row["source"], row["ordinal"]): row["case"]
                for row in rows}
    supplied = {}
    for binding in bindings:
        ident = binding.get("identity", {})
        key = (ident.get("category"), ident.get("path"), ident.get("ordinal"))
        if key in supplied:
            raise ValueError("duplicate original case binding")
        supplied[key] = binding
    if set(supplied) != set(expected):
        raise ValueError("missing or extra original case binding")
    for key, case in expected.items():
        binding = supplied[key]
        source = sources.get(key[1])
        if (source is None or binding.get("case") != case
                or binding.get("source_sha256") != source["sha256"]
                or binding.get("input_bytes") != case["input"].encode("ascii")):
            raise ValueError("original case binding changed during measurement")


def _native_rows(discovery, bindings):
    """Invoke the native reference component on exact discovered cases."""
    groups_by_source = {}
    for item in bindings:
        source_case = next(row["case"] for file_record in discovery["files"]
                           if file_record.get("path") == item["identity"]["path"]
                           for row in file_record.get("cases", [])
                           if row.get("ordinal") == item["identity"]["ordinal"])
        key = (item["identity"]["category"], item["identity"]["path"])
        if key not in groups_by_source:
            groups_by_source[key] = [[], item["source_sha256"],
                                    Path(discovery["source_root"], item["identity"]["path"]).read_bytes()]
        groups_by_source[key][0].append((item["identity"]["ordinal"], source_case))
    groups = [(path, [case for _, case in entries], category, digest,
               [ordinal for ordinal, _ in entries], snapshot)
              for (category, path), (entries, digest, snapshot) in groups_by_source.items()]
    run_reference.build_runner()

    def invoke(lines):
        return subprocess.run([str(run_reference.BINARY)], input="".join(lines).encode("ascii"),
                              capture_output=True, check=True,
                              cwd=run_reference.SOURCE / "test").stdout

    # This producer is an isolated batch; preserve the legacy helper's global
    # request counter so invoking this KAT cannot perturb other verification.
    request_sequence = run_reference._request_sequence
    try:
        observed = run_reference.replay_cases(groups, invoke)
    finally:
        run_reference._request_sequence = request_sequence
    observed_by_identity = {}
    for raw in observed:
        identity = raw.get("identity", {})
        key = (identity.get("category"), identity.get("source"), identity.get("ordinal"))
        if key in observed_by_identity:
            raise ValueError("native producer returned duplicate discovery identity")
        observed_by_identity[key] = raw
    expected_keys = {(item["identity"]["category"], item["identity"]["path"],
                      item["identity"]["ordinal"]) for item in bindings}
    # Decoder failures still carry one ledger row per requested case. Do not
    # discard the entire batch because one frame was absent or truncated.
    if set(observed_by_identity) != expected_keys:
        missing = expected_keys - set(observed_by_identity)
        extra = set(observed_by_identity) - expected_keys
        if extra:
            raise ValueError("native producer returned identities outside requested discovery cases")
        for category, source, ordinal in missing:
            item = next(item for item in bindings if item["identity"]["category"] == category
                        and item["identity"]["path"] == source
                        and item["identity"]["ordinal"] == ordinal)
            observed_by_identity[(category, source, ordinal)] = {
                "identity": {"category": category, "source": source, "ordinal": ordinal},
                "source_sha256": item["source_sha256"], "case": item["case"],
                "effective_input_hex": item["input_bytes"].hex(),
                "status": "unreliable-not-run", "error": "native decoder omitted requested identity",
                "raw_observation": None}
    rows = []
    for item in bindings:
        ident = item["identity"]
        raw = observed_by_identity[(ident["category"], ident["path"], ident["ordinal"])]
        if (raw.get("source_sha256") != item["source_sha256"]
                or raw.get("case") != item["case"]
                or raw.get("effective_input_hex") is None):
            raise ValueError("native producer source, case, or input does not match discovery")
        case = raw["case"]
        common = {"id": f"{ident['category']}:{ident['path']}#{ident['ordinal']}",
                  "category": ident["category"], "source": ident["path"],
                  "ordinal": ident["ordinal"], "source_sha256": item["source_sha256"],
                  "adapter_error": raw.get("error"), "raw_observation": raw.get("raw_observation"),
                  "assertion": raw.get("judgment")}
        if ident["category"] == "operators":
            input_bytes = bytes.fromhex(raw["effective_input_hex"])
            # Trust decoder status/typed value, never re-parse a raw frame:
            # a miscorrelated or malformed frame may contain a plausible verdict.
            unsupported = raw.get("status") == "unreliable-not-run" and raw.get("error") == "unknown operator"
            measured = raw.get("status") in ("pass", "fail", "unsupported-capture",
                                               "missing-expectation", "indeterminate-expectation",
                                               "unsupported-expectation", "malformed-expectation")
            verdict = raw.get("operator_observation") if measured else None
            if verdict is not None and type(verdict) is not bool:
                measured = False
                verdict = None
            observation = raw.get("raw_observation")
            if isinstance(observation, dict):
                evidence_bytes = json.dumps(observation, sort_keys=True, separators=(",", ":")).encode("utf-8")
            elif isinstance(observation, str):
                evidence_bytes = observation.encode("utf-8", "surrogateescape")
            else:
                evidence_bytes = b""
            evidence = base64.b64encode(evidence_bytes).decode("ascii")
            if not measured and not unsupported:
                rows.append({**common, "observation": None,
                             "adapter_error": raw.get("error") or raw.get("status") or "missing_observation",
                             "assertion": "unavailable", "raw_response_base64": evidence,
                             "effective_input_hex": input_bytes.hex(),
                             "effective_input_sha256": hashlib.sha256(input_bytes).hexdigest(),
                             "effective_param_hex": raw.get("effective_param_hex"),
                             "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1"})
                continue
            expectation_state = run_reference.expectation_state(case, "operators")
            expected = bool(case["ret"]) if expectation_state == "declared" else None
            rows.append({**common, "expected_raw": case.get("ret"),
                         "expected_state": expectation_state,
                         "expected": expected,
                         "observation": None if unsupported else verdict,
                         "adapter_error": "unsupported_operator" if unsupported else None,
                         "assertion": ("unavailable" if not measured else
                             None if unsupported else
                             "not_asserted" if expectation_state != "declared" else
                             "pass" if verdict is expected else "fail"),
                         "effective_input_hex": input_bytes.hex(),
                         "effective_input_sha256": hashlib.sha256(input_bytes).hexdigest(),
                         "effective_param_hex": raw["effective_param_hex"],
                         "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1"})
        else:
            input_bytes = bytes.fromhex(raw["effective_input_hex"])
            actual = raw.get("actual")
            expected_state = run_reference.expectation_state(case, "transformations")
            expected = case.get("output")
            expected_bytes = (run_reference.upstream_json2bin(expected).encode("utf-8", "surrogateescape")
                              if expected_state == "declared" else None)
            projected_expected_state = ("assertable" if expected_state == "declared" else
                                        "missing" if expected_state == "missing" else
                                        "invalid_expected_output")
            unsupported = (raw.get("status") == "unreliable-not-run"
                           and raw.get("error") == "unknown transformation")
            invalid = raw.get("status") == "invalid-input"
            # A validly framed ERROR is an authentic producer result, but not a
            # transformed byte value. Keep the frame, reason and identity.
            if unsupported:
                rows.append({**common, "adapter_error": "unsupported_transformation",
                             "input_hex": input_bytes.hex(),
                             "input_sha256": hashlib.sha256(input_bytes).hexdigest(),
                             "conversion_evidence": "upstream_json2bin_v1",
                             "expected_output_hex": expected_bytes.hex() if expected_bytes is not None else None,
                             "expected_output_raw": expected,
                             "expected_output_state": projected_expected_state,
                             "actual_output_hex": None,
                             "observation_status": "unsupported_operation",
                             "observation_reason": raw.get("error"),
                             "raw_response_base64": base64.b64encode(
                                 (raw.get("raw_observation") or "").encode("ascii")).decode("ascii"),
                             "actual_equals_expected": None, "assertion": "unavailable"})
                continue
            valid_statuses = ("pass", "fail", "missing-expectation", "indeterminate-expectation",
                              "unsupported-expectation", "malformed-expectation", "unsupported-capture")
            if raw.get("status") not in valid_statuses or not isinstance(actual, str):
                rows.append({**common, "adapter_error": raw.get("error") or raw.get("status") or "missing_observation",
                             "input_hex": input_bytes.hex(), "input_sha256": hashlib.sha256(input_bytes).hexdigest(),
                             "conversion_evidence": "upstream_json2bin_v1", "actual_output_hex": None,
                             "raw_observation": raw.get("raw_observation"),
                             "raw_response_base64": base64.b64encode((raw.get("raw_observation") or "").encode("ascii", "replace")).decode("ascii"),
                             "observation_status": "unavailable", "observation_reason": raw.get("error") or raw.get("status"),
                             "expected_output_hex": expected_bytes.hex() if expected_bytes is not None else None,
                             "expected_output_raw": expected, "expected_output_state": projected_expected_state,
                             "actual_equals_expected": None, "assertion": "unavailable"})
                continue
            rows.append({**common, "input_hex": input_bytes.hex(),
                         "input_sha256": hashlib.sha256(input_bytes).hexdigest(),
                         "conversion_evidence": "upstream_json2bin_v1",
                         "expected_output_hex": expected_bytes.hex() if expected_bytes is not None else None,
                         "expected_output_raw": expected, "expected_output_state": projected_expected_state,
                         "actual_output_hex": actual,
                         "raw_response_base64": base64.b64encode(
                             (raw.get("raw_observation") or "").encode("ascii")).decode("ascii"),
                         "observation_status": "unsupported_operation" if unsupported else "invalid_result" if invalid else "observed",
                         "observation_reason": raw.get("error") if unsupported or invalid else None,
                         "raw_observation": raw.get("raw_observation"),
                         "actual_equals_expected": (bytes.fromhex(actual) == expected_bytes
                                                     if actual is not None and expected_bytes is not None else None),
                         "assertion": ("not_asserted" if projected_expected_state == "missing" else
                                       "invalid_expectation" if projected_expected_state != "assertable" else
                                       "unavailable" if actual is None else
                                       "pass" if bytes.fromhex(actual) == expected_bytes else "fail")})
    return rows


def _rust_rows(bindings, *, canned_output=None):
    """Invoke the exact operator/transform component adapter on admitted bytes."""
    requests = []
    for item in bindings:
        ident = item["identity"]
        case = item["case"]
        input_hex = item["input_bytes"].hex()
        request_id = f"id:{ident['category']}:{ident['path']}#{ident['ordinal']}"
        if ident["category"] == "operators":
            param_hex = case["param"].encode("utf-8").hex()
            request = f"{case['name']}\t{input_hex}\t{param_hex}"
        else:
            request = f"transform-{case['name']}\t{input_hex}"
        requests.append(f"{request_id}\t{request}\n")
    if canned_output is None:
        completed = subprocess.run(
        ["cargo", "run", "--quiet", "--manifest-path",
         str(HERE.parent / "unit-replay" / "Cargo.toml")],
        input="".join(requests).encode("ascii"), capture_output=True, check=True,
        cwd=HERE.parents[1])
        output = completed.stdout
    else:
        # Component boundary injection for isolated KATs: responses are
        # ordinary protocol bytes, never executable commands or process data.
        output = canned_output
    if output and not output.endswith(b"\n"):
        raise ValueError("truncated Rust component output")
    response_lines = output[:-1].split(b"\n") if output else []
    responses = {}
    for line in response_lines:
        identity, separator, raw = line.partition(b"\t")
        if not separator or identity in responses:
            raise ValueError("Rust component response missing or duplicate identity")
        responses[identity.decode("ascii")] = raw
    expected_ids = {f"id:{x['identity']['category']}:{x['identity']['path']}#{x['identity']['ordinal']}" for x in bindings}
    if set(responses) != expected_ids:
        raise ValueError("Rust component response identities do not match requests")
    rows = []
    for item in bindings:
        ident = item["identity"]
        response = responses[f"id:{ident['category']}:{ident['path']}#{ident['ordinal']}"]
        case = item["case"]
        common = {"id": f"{ident['category']}:{ident['path']}#{ident['ordinal']}",
                  "category": ident["category"], "source": ident["path"],
                  "ordinal": ident["ordinal"], "source_sha256": item["source_sha256"],
                  "adapter_error": ("unsupported_operator" if ident["category"] == "operators" and response == b"not_supported_operator" else None)}
        if ident["category"] == "operators":
            if response not in (b"observed\t0", b"observed\t1", b"not_supported_operator"):
                raise ValueError(f"invalid Rust operator observation: {response!r}")
            unsupported = response == b"not_supported_operator"
            observed = response.endswith(b"1") if not unsupported else None
            input_bytes = item["input_bytes"]
            param_bytes = case["param"].encode("utf-8")
            expectation = case.get("ret")
            expected_valid = type(expectation) is int and expectation in (0, 1)
            observed = response.endswith(b"1") if not unsupported else None
            rows.append({**common, "expected_raw": expectation,
                         "expected": bool(expectation) if expected_valid else None,
                         "raw_observation": response.decode("ascii"),
                         "raw_response_base64": base64.b64encode(response).decode("ascii"),
                         "observation": observed,
                         "expectation_status": "assertable" if expected_valid else "missing" if "ret" not in case else "invalid",
                         "assertion": (None if unsupported else "unavailable" if not expected_valid else "pass" if observed is bool(expectation) else "fail"),
                         "effective_input_hex": input_bytes.hex(),
                         "effective_input_sha256": hashlib.sha256(input_bytes).hexdigest(),
                         "effective_param_hex": param_bytes.hex(),
                         "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1"})
        else:
            actual = response.decode("ascii")
            expected_state = ("assertable" if isinstance(case.get("output"), str) else
                              "missing" if "output" not in case else "invalid_expected_output")
            unsupported = response == b"unsupported_transformation"
            invalid = not unsupported and (len(actual) % 2 or any(c not in "0123456789abcdef" for c in actual))
            if unsupported or invalid:
                input_bytes = item["input_bytes"]
                rows.append({**common, "adapter_error": "unsupported_transformation" if unsupported else "invalid_transform_result",
                             "input_hex": input_bytes.hex(),
                             "input_sha256": hashlib.sha256(input_bytes).hexdigest(),
                             "conversion_evidence": "upstream_json2bin_v1",
                             "raw_observation": actual,
                             "raw_response_base64": base64.b64encode(response).decode("ascii"),
                             "actual_output_hex": None,
                             "observation_status": "unsupported_operation" if unsupported else "invalid_result",
                             "observation_reason": "unsupported_transformation" if unsupported else "invalid_hex_output",
                         "expected_output_state": expected_state,
                             "expected_output_raw": case.get("output"), "expected_output_hex": None,
                             "actual_equals_expected": None, "assertion": "unavailable"})
                continue
            if len(actual) % 2 or any(c not in "0123456789abcdef" for c in actual):
                raise ValueError(f"invalid Rust transformation output: {actual!r}")
            input_bytes = item["input_bytes"]
            expected_bytes = (run_reference.upstream_json2bin(case["output"]).encode("utf-8", "surrogateescape")
                              if expected_state == "assertable" else None)
            equal = bytes.fromhex(actual) == expected_bytes if expected_bytes is not None else None
            rows.append({**common, "input_hex": input_bytes.hex(),
                         "input_sha256": hashlib.sha256(input_bytes).hexdigest(),
                         "conversion_evidence": "upstream_json2bin_v1",
                         "raw_observation": response.decode("ascii"),
                         "raw_response_base64": base64.b64encode(response).decode("ascii"),
                         "expected_output_hex": expected_bytes.hex() if expected_bytes is not None else None,
                         "expected_output_raw": case.get("output"),
                         "expected_output_state": expected_state, "actual_output_hex": actual,
                         "actual_equals_expected": equal,
                         "observation_status": "observed",
                         "observation_reason": None,
                         "assertion": ("not_asserted" if expected_state == "missing" else
                                       "invalid_expectation" if expected_state != "assertable" else
                                       "pass" if equal else "fail")})
    return rows


def measure(snapshots=None, *, source_root=None, source_revision=None, include_paths=None):
    """Run both real producers against a fresh, explicitly bound snapshot.

    ``snapshots`` is an optional mapping of synthetic source names to bytes;
    no module globals or caller-owned files are modified/read during the run.
    """
    batch = fruit_batch_ledger.discover(snapshots, source_root=source_root,
                                        source_revision=source_revision, include_paths=include_paths)
    try:
        _verify_discovery_sources(batch["discovery"], batch["sources"])
        _verify_case_bindings(batch["discovery"], batch["sources"], batch["bindings"], include_paths)
        # Both actual component producers receive the exact five discovery
        # bindings. Their outputs are correlated by source identity, never by
        # request or response position.
        native = {"side": "native", "producer": paired_report.PRODUCERS["native"],
                  "source_sha256": "per-row",
                  "rows": _native_rows(batch["discovery"], batch["bindings"])}
        rust = {"side": "rust", "producer": paired_report.PRODUCERS["rust"],
                "source_sha256": "per-row", "rows": _rust_rows(batch["bindings"])}
        _verify_discovery_sources(batch["discovery"], batch["sources"])
        _verify_case_bindings(batch["discovery"], batch["sources"], batch["bindings"], include_paths)
        return {"discovery": batch["discovery"], "native": native, "rust": rust,
                "source_bytes_base64": {path: base64.b64encode(record["bytes"]).decode("ascii")
                                         for path, record in batch["sources"].items()},
                "report": paired_report.report(batch["discovery"], native, rust),
                "scope": {"measured": "native and Rust contains/lowercase/none component rows",
                          "unavailable": []},
                "bindings": batch["bindings"],
                "_temporary_directory": batch["_temporary_directory"]}
    except BaseException:
        batch["_temporary_directory"].cleanup()
        raise


if __name__ == "__main__":
    result = measure()
    result.pop("_temporary_directory", None)
    print(json.dumps(result, indent=2, sort_keys=True))
