#!/usr/bin/env python3
"""Translate FTW YAML fixtures to loss-aware, offline transaction records.

This module never opens sockets or interprets fixture destinations. It preserves
the decoded input mapping (including absent fields), provides UTF-8 byte views
for textual transaction fields, and carries upstream output predicates intact.
"""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
from typing import Any, Iterator, Mapping

import yaml


class FixtureError(ValueError):
    """Malformed fixture with source identity."""


@dataclass(frozen=True)
class Stage:
    source: str
    rule_id: Any
    test_id: Any
    index: int
    # Exact parsed FTW input; destination fields are retained as data only.
    input: Mapping[str, Any]
    # UTF-8 representation of textual HTTP fields; binary body stays as source value.
    request_bytes: Mapping[str, bytes]
    response_bytes: Mapping[str, bytes]
    predictions: Any
    predictions_present: bool
    # Original decoded metadata records, retained without interpreting keys.
    fixture_metadata: Mapping[str, Any]
    test_metadata: Mapping[str, Any]
    stage_metadata: Mapping[str, Any]


@dataclass(frozen=True)
class Case:
    source: str
    rule_id: Any
    test_id: Any
    stages: tuple[Stage, ...]


def _mapping(value: Any, where: str) -> Mapping[str, Any]:
    if not isinstance(value, Mapping):
        raise FixtureError(f"{where}: expected mapping, got {type(value).__name__}")
    return value


def _bytes_fields(values: Mapping[str, Any], fields: tuple[str, ...], where: str) -> dict[str, bytes]:
    result: dict[str, bytes] = {}
    for key in fields:
        if key not in values:
            continue
        value = values[key]
        if not isinstance(value, str):
            raise FixtureError(f"{where}.{key}: expected text for byte-preserving adapter")
        result[key] = value.encode("utf-8")
    return result


def parse_fixture(raw: bytes, source: str = "<bytes>") -> tuple[Case, ...]:
    """Parse one fixture without dropping cases, stages, fields, or predicates."""
    try:
        # Use the pinned YAML implementation used by the official fixture
        # tooling, rather than the historical structural subset parser. In
        # particular, YAML block scalars are sensitive to physical blank
        # lines, indentation indicators, and chomping indicators; reconstructing
        # those from filtered indentation records silently changes HTTP bytes.
        document = yaml.safe_load(raw.decode("utf-8"))
    except (yaml.YAMLError, UnicodeDecodeError) as error:
        raise FixtureError(f"{source}: YAML parse failed: {error}") from error
    # Comment-only YAML files occur in the supplied corpus; they contain no
    # executable case and therefore contribute zero cases rather than failing.
    if document is None:
        return ()
    root = _mapping(document, source)
    raw_cases = root.get("tests", [])
    if not isinstance(raw_cases, list):
        raise FixtureError(f"{source}:tests: expected sequence, got {type(raw_cases).__name__}")
    cases: list[Case] = []
    for case_index, item in enumerate(raw_cases):
        where = f"{source}:tests[{case_index}]"
        test = _mapping(item, where)
        raw_stages = test.get("stages", [])
        if not isinstance(raw_stages, list):
            raise FixtureError(f"{where}.stages: expected sequence, got {type(raw_stages).__name__}")
        stages: list[Stage] = []
        for index, raw_stage in enumerate(raw_stages):
            stage_where = f"{where}.stages[{index}]"
            stage = _mapping(raw_stage, stage_where)
            input_record = _mapping(stage.get("input", {}), stage_where + ".input")
            request = _bytes_fields(input_record, ("method", "uri", "version", "data", "body"), stage_where + ".input")
            # FTW response_status is commonly numeric; retain its exact parsed
            # YAML value in input rather than coercing it to a byte string.
            response = _bytes_fields(input_record, ("response_body", "response_data"), stage_where + ".input")
            if isinstance(input_record.get("response_status"), str):
                response["response_status"] = input_record["response_status"].encode("utf-8")
            stages.append(Stage(source, root.get("rule_id"), test.get("test_id"), index,
                                dict(input_record), request, response, stage.get("output"), "output" in stage,
                                dict(root), dict(test), dict(stage)))
        cases.append(Case(source, root.get("rule_id"), test.get("test_id"), tuple(stages)))
    return tuple(cases)


def load_tree(root: Path) -> Iterator[Case]:
    """Yield all cases in deterministic path/source order; never filters fixtures."""
    if not root.is_dir():
        raise FixtureError(f"fixture directory does not exist: {root}")
    for path in sorted((*root.rglob("*.yaml"), *root.rglob("*.yml"))):
        yield from parse_fixture(path.read_bytes(), path.relative_to(root).as_posix())


def evaluate_log_ids(predictions: Any, observed_ids: set[int] | None) -> list[str]:
    """Evaluate FTW rule-ID predicates against a stage's observed log.

    ``None`` means no log observation was obtained; an empty set is an
    observed log containing no rule identifiers. Do not conflate the two.
    """
    if predictions is None:
        return []
    output = _mapping(predictions, "output")
    log = output.get("log")
    if log is None:
        return []
    log = _mapping(log, "output.log")
    failures: list[str] = []
    for key, should_exist in (("expect_ids", True), ("expect_id", True),
                              ("no_expect_ids", False), ("no_expect_id", False)):
        if key not in log:
            continue
        expected = log[key]
        ids = expected if isinstance(expected, list) else [expected]
        for rule_id in ids:
            try:
                if isinstance(rule_id, bool):
                    raise ValueError("boolean is not a rule ID")
                numeric_id = int(rule_id)
            except (TypeError, ValueError, OverflowError) as error:
                raise FixtureError(f"output.log.{key}: invalid rule ID {rule_id!r}") from error
            if observed_ids is None:
                failures.append(f"{key} {rule_id}: missing observation")
                continue
            present = numeric_id in observed_ids
            if present != should_exist:
                failures.append(f"{key} {rule_id}: {'present' if present else 'absent'}")
    return failures


def evaluate_status(predictions: Any, observed_status: int | None) -> dict[str, Any] | None:
    """Compare an FTW output status only with an actually observed host status.

    ModSecurity's intervention status is not necessarily the host's response
    status. Callers must pass None when no host response status was observed.
    """
    if predictions is None:
        return None
    output = _mapping(predictions, "output")
    if "status" not in output:
        return None
    expected = output["status"]
    if isinstance(expected, bool) or not isinstance(expected, int):
        raise FixtureError(f"output.status: invalid HTTP status {expected!r}")
    if observed_status is None:
        result = "missing_observation"
    else:
        result = "pass" if observed_status == expected else "fail"
    return {"expected": expected, "observed": observed_status, "result": result}
