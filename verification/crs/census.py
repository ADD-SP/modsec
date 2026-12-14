#!/usr/bin/env python3
"""Audit converter JSONL streams without treating scenarios as stages."""
import collections
import json
import sys


def read_jsonl(path):
    with open(path, encoding="utf-8") as stream:
        for number, line in enumerate(stream, 1):
            line = line.rstrip("\n")
            if not line:
                continue
            if "manifest" in path.rsplit("/", 1)[-1]:
                if not line.startswith("MANIFEST "):
                    raise ValueError(f"{path}:{number}: missing MANIFEST prefix")
                line = line[len("MANIFEST "):]
            yield json.loads(line)


def main():
    if len(sys.argv) != 3:
        raise SystemExit("usage: census.py CASES_JSONL MANIFEST_JSONL")
    cases = list(read_jsonl(sys.argv[1]))
    records = list(read_jsonl(sys.argv[2]))
    manifest_cases = [r["case"] for r in records if isinstance(r.get("case"), dict)]
    stages = sum(len(c.get("assertions", [])) for c in manifest_cases)
    projected = sum(len(c.get("transactions", [])) for c in manifest_cases)
    output_keys, log_keys, types = collections.Counter(), collections.Counter(), collections.Counter()
    classifications = collections.Counter()
    for case in manifest_cases:
        assert len(case.get("transactions", [])) == len(case.get("assertions", [])), (
            "stage projection mismatch", case.get("case_id")
        )
        for stage in case.get("assertions", []):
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
    print(json.dumps({"transport_scenarios": len(cases), "manifest_scenarios": len(manifest_cases),
                      "manifest_records": len(records), "projected_transactions": projected,
                      "assertion_stages": stages, "output_assertions": dict(sorted(output_keys.items())),
                      "log_assertions": dict(sorted(log_keys.items())), "value_types": dict(sorted(types.items())),
                      "stage_classification_counts": dict(sorted(classifications.items()))}, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
