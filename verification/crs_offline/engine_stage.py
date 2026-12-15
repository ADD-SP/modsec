#!/usr/bin/env python3
"""Encode supported request fields for the offline Rust Engine stage bridge."""
from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
from pathlib import Path

from adapter import parse_fixture


def _unknown_paths(value: object, prefix: str) -> list[str]:
    """Return nested input keys the stage bridge does not interpret."""
    known = {"method", "uri", "version", "headers", "data", "body", "response_status",
             "response_headers", "response_body"}
    found: list[str] = []
    if isinstance(value, dict):
        for key, child in value.items():
            path = f"{prefix}.{key}" if prefix else str(key)
            if (prefix == "" and key not in known) or prefix:
                found.append(path)
            found.extend(_unknown_paths(child, path))
    return found


def stage_expectations(case: object) -> list[dict[str, object]]:
    """Keep decoded predicates, identity and support assessment separate from verdicts."""
    stages = case.stages
    result = []
    for stage in stages:
        predicates = stage.predictions
        predicate_states = _predicate_states(predicates)
        result.append({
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

    def classify(key: str, child: object, child_path: str) -> None:
        if key == "status":
            state = "supported" if isinstance(child, int) and not isinstance(child, bool) else "invalid"
            states.append({"path": child_path, "state": state})
        elif key in {"expect_id", "no_expect_id"}:
            state = "supported" if isinstance(child, int) and not isinstance(child, bool) else "invalid"
            states.append({"path": child_path, "state": state})
        elif key in {"expect_ids", "no_expect_ids"}:
            valid = isinstance(child, list) and all(isinstance(item, int) and not isinstance(item, bool) for item in child)
            states.append({"path": child_path, "state": "supported" if valid else "invalid"})
        elif isinstance(child, dict):
            if not child:
                states.append({"path": child_path, "state": "unknown"})
            else:
                for nested_key, nested in child.items():
                    classify(str(nested_key), nested, f"{child_path}.{nested_key}")
        else:
            states.append({"path": child_path, "state": "unknown"})

    for key, child in value.items():
        child_path = f"{path}.{key}"
        if key == "log" and not isinstance(child, dict):
            states.append({"path": child_path, "state": "invalid"})
        else:
            classify(str(key), child, child_path)
    return states


def encode(rules: bytes, fixture: Path, test_id: str) -> tuple[bytes, list[str]]:
    cases = parse_fixture(fixture.read_bytes(), fixture.name)
    matches = [item for item in cases if str(item.test_id) == test_id]
    if not matches:
        raise ValueError(f"test_id {test_id!r} not found")
    if len(matches) != 1:
        raise ValueError(f"test_id {test_id!r} is ambiguous ({len(matches)} cases)")
    case = matches[0]
    if not case.stages:
        raise ValueError("fixture has no stages")
    lines = ["RULES\t" + rules.hex()]
    unsupported: list[str] = []
    for index, stage in enumerate(case.stages):
        if stage.index != index:
            raise ValueError("malformed stage ordering")
        values = stage.input
        unsupported.extend(f"stage_{index}:input.{path}" for path in _unknown_paths(values, "")
                           if path not in values)
        if "method" not in values:
            raise ValueError(f"stage {index}: missing method")
        method = values["method"]
        if not isinstance(method, str):
            raise ValueError(f"stage {index}: method is not text")
        allowed = {"method", "uri", "version", "headers", "data", "body", "response_status", "response_headers", "response_body"}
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
            if not isinstance(name, str) or not isinstance(value, str):
                raise ValueError(f"stage {index}: header names and values must be text")
            lines.append(f"HEADER\t{index}\t{name.encode().hex()}\t{value.encode().hex()}")
        if "data" in values and "body" in values:
            raise ValueError(f"stage {index}: both data and body supplied")
        body_field = "data" if "data" in values else "body" if "body" in values else None
        if body_field is not None:
            body = values[body_field]
            if not isinstance(body, str):
                raise ValueError(f"stage {index}: {body_field} must be text")
            lines.append(f"BODY\t{index}\t{body.encode().hex()}")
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
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("rules", type=Path)
    parser.add_argument("test_id")
    parser.add_argument("--runner", required=True, type=Path, help="built modsec-unit-replay executable")
    args = parser.parse_args()
    fixture_bytes = args.fixture.read_bytes()
    rules_bytes = args.rules.read_bytes()
    wire, unsupported = encode(rules_bytes, args.fixture, args.test_id)
    result = subprocess.run([str(args.runner), "--stage"], input=wire, capture_output=True, check=False)
    report = {"test_id": args.test_id, "fixture": args.fixture.name,
              "fixture_sha256": hashlib.sha256(fixture_bytes).hexdigest(),
              "rules_bytes": len(rules_bytes), "rules_sha256": hashlib.sha256(rules_bytes).hexdigest(),
              "stage_output": result.stdout.decode("utf-8", errors="replace"),
              "stderr": result.stderr.decode("utf-8", errors="replace"),
              "returncode": result.returncode, "unsupported_or_unobserved": unsupported,
              "prepared_stages": stage_expectations(next(case for case in parse_fixture(fixture_bytes, args.fixture.name)
                                                          if str(case.test_id) == args.test_id))}
    print(json.dumps(report, indent=2))
    if result.returncode:
        raise SystemExit(result.returncode)


if __name__ == "__main__":
    main()
