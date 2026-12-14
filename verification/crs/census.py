#!/usr/bin/env python3
"""Audit converted FTW scenarios and enumerate installed stage projections."""
import collections
import json
import sys
import os


def read_jsonl(path):
    with open(path, encoding="utf-8") as stream:
        for number, line in enumerate(stream, 1):
            line = line.rstrip("\n")
            if not line:
                continue
            if "manifest" in path.rsplit("/", 1)[-1]:
                # Accept either converter stderr or the prefix-stripped stream
                # produced by run-census.sh.
                if line.startswith("MANIFEST "):
                    line = line[len("MANIFEST "):]
            yield json.loads(line)


def main():
    if len(sys.argv) not in (3, 4):
        raise SystemExit("usage: census.py CASES_JSONL MANIFEST_JSONL [EXPECTED_SCENARIOS]")
    cases = list(read_jsonl(sys.argv[1]))
    records = list(read_jsonl(sys.argv[2]))
    manifest_cases = [r["case"] for r in records if isinstance(r.get("case"), dict)]
    reasons = collections.Counter()
    for record in records:
        if isinstance(record.get("case"), dict):
            case = record["case"]
            for stage in case.get("assertions", []):
                if stage.get("projection_status") != "representable":
                    why = stage.get("projection_reason")
                    if isinstance(why, list):
                        reasons.update(str(item) for item in why)
                    elif why:
                        reasons[str(why)] += 1
        elif record.get("status") == "pending":
            reasons[str(record.get("reason", "pending manifest record without reason"))] += 1
    stages = sum(len(c.get("assertions", [])) for c in manifest_cases)
    projected = sum(len(c.get("transactions", [])) for c in manifest_cases)
    representable = sum(
        stage.get("projection_status") == "representable"
        for case in manifest_cases for stage in case.get("assertions", [])
    )
    output_keys, log_keys, types = collections.Counter(), collections.Counter(), collections.Counter()
    classifications, input_fields, input_types = collections.Counter(), collections.Counter(), collections.Counter()
    omitted_fields, defaults, payload_refs = collections.Counter(), collections.Counter(), collections.Counter()
    # Fields directly represented by parse_case; aliases/multiple source fields
    # that feed a single transaction field are enumerated explicitly.
    projectable = {
        "method": "method", "uri": "uri", "version": "version",
        "headers": "request_headers", "data": "request_body",
        "encoded_request": "request_line+request_headers+request_body",
        "source_addr": "client_ip", "source_port": "client_port",
        "dest_addr": "server_ip", "port": "server_port", "status": "status",
        "protocol": "protocol", "response_headers": "response_headers",
        "response_body": "response_body", "autocomplete_headers": "request_headers",
    }
    for case in manifest_cases:
        assert len(case.get("transactions", [])) == len(case.get("assertions", [])), (
            "stage projection mismatch", case.get("case_id")
        )
        for stage, tx in zip(case.get("assertions", []), case.get("transactions", [])):
            raw = stage.get("raw_input")
            classifications["stage.input.present" if isinstance(raw, dict) else "stage.input.missing"] += 1
            if isinstance(raw, dict):
                for key, value in raw.items():
                    input_fields[key] += 1
                    input_types[f"{key}:{type(value).__name__}"] += 1
                    if key not in projectable:
                        omitted_fields[key] += 1
            for key, target in projectable.items():
                present = isinstance(raw, dict) and key in raw
                if not present:
                    omitted_fields[key] += 1
                    if target in tx:
                        defaults[f"{key}->{target}"] += 1
            if isinstance(raw, dict):
                for key in ("data", "response_body", "encoded_request"):
                    value = raw.get(key)
                    if isinstance(value, str) and ("/" in value or "\\" in value):
                        payload_refs[key] += 1
            output = stage.get("raw_output") or {}
            classifications["stage.output.present" if output else "stage.output.empty"] += 1
            classifications[f"stage.projection.{stage.get('projection_status', 'missing')}"] += 1
            if not isinstance(output, dict):
                classifications["invalid-output-shape"] += 1
                continue
            for key, value in output.items():
                output_keys[key] += 1
                types[f"output.{key}:{type(value).__name__}"] += 1
                classifications[f"output.{key}"] += 1
            log = output.get("log")
            if isinstance(log, dict):
                for key, value in log.items():
                    log_keys[key] += 1
                    types[f"output.log.{key}:{type(value).__name__}"] += 1
                    classifications[f"output.log.{key}"] += 1
    assert len(cases) == len(manifest_cases), ("case/manifest scenario mismatch", len(cases), len(manifest_cases))
    assert stages == projected, ("aggregate stage projection mismatch", stages, projected)
    # Full installed corpus baseline: resolved request uri/version projection must
    # not silently regress into pending or disappear from the manifest.
    assert representable == 5334, ("representable stage count regressed", representable)
    if len(sys.argv) == 4:
        expected = int(sys.argv[3])
        assert (len(cases), len(manifest_cases), stages) == (expected, expected, 5334), (
            "corpus count mismatch", len(cases), len(manifest_cases), stages, expected
        )
    assert all(isinstance(record.get("reason"), str) and record["reason"] for record in records
               if record.get("status") == "pending" and not isinstance(record.get("case"), dict)), \
        "pending/non-scenario manifest record lacks an explicit reason"
    print(json.dumps({"transport_scenarios": len(cases), "manifest_scenarios": len(manifest_cases),
                      "manifest_records": len(records), "projected_transactions": projected,
                      "assertion_stages": stages, "representable_stages": representable,
                      "input_field_usages": dict(sorted(input_fields.items())),
                      "input_value_types": dict(sorted(input_types.items())),
                      "omitted_input_field_usages": dict(sorted(omitted_fields.items())),
                      "synthetic_defaults_used": dict(sorted(defaults.items())),
                      "payload_reference_candidates": dict(sorted(payload_refs.items())),
                      "projectable_input_fields": projectable,
                      "output_assertions": dict(sorted(output_keys.items())),
                      "log_assertions": dict(sorted(log_keys.items())), "value_types": dict(sorted(types.items())),
                      "stage_classification_counts": dict(sorted(classifications.items())),
                      "unsupported_projection_and_skipped_reason_counts": dict(sorted(reasons.items()))}, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
