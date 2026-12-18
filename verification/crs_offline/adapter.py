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
import base64
import re


class FixtureError(ValueError):
    """Malformed fixture with source identity."""


def materialize_request(input_record: Mapping[str, Any]) -> dict[str, Any]:
    """Apply go-ftw request defaults and decode its verbatim raw request form.

    FTW's encoded_request is standard base64 of an HTTP request. Parse only the
    ASCII framing and retain body bytes verbatim; headers remain an ordered
    pair list so duplicates and source ordering survive the adapter.
    """
    result = dict(input_record)
    if "encoded_request" not in result:
        result.setdefault("method", "GET")
        result.setdefault("uri", "/status/200")
        result.setdefault("version", "HTTP/1.1")
        return result
    encoded = result["encoded_request"]
    if not isinstance(encoded, str):
        raise FixtureError("input.encoded_request: expected base64 text")
    try:
        raw = base64.b64decode(encoded, validate=True)
    except ValueError as error:
        raise FixtureError(f"input.encoded_request: invalid base64 HTTP request: {error}") from error
    if result.get("data") not in (None, ""):
        raise FixtureError("input: nonempty data conflicts with encoded_request")
    head, sep, body = raw.partition(b"\r\n\r\n")
    if not sep:
        head, sep, body = raw.partition(b"\n\n")
    lines = head.splitlines()
    request = re.fullmatch(rb"([^ ]+) ([^ ]+) ([^ ]+)", lines[0]) if lines else None
    if request is None:
        raise FixtureError("input.encoded_request: malformed HTTP request line")
    try:
        parsed_request = tuple(part.decode("ascii") for part in request.groups())
    except UnicodeDecodeError as error:
        raise FixtureError("input.encoded_request: non-ASCII request line") from error
    # go-ftw returns NewRawRequest directly: explicit structured fields are
    # not merged into or allowed to override this wire request.
    result["method"], result["uri"], result["version"] = parsed_request
    parsed_headers: list[list[str]] = []
    for line in lines[1:]:
        if b":" not in line:
            raise FixtureError("input.encoded_request: malformed HTTP header")
        name, value = line.split(b":", 1)
        try:
            parsed_headers.append([name.decode("ascii"), value.lstrip(b" \t")])
        except UnicodeDecodeError as error:
            raise FixtureError("input.encoded_request: non-ASCII header name") from error
    result["headers"] = parsed_headers
    if body and "data" not in result and "body" not in result:
        result["data_bytes"] = body
    result.setdefault("method", "GET")
    result.setdefault("uri", "/status/200")
    result.setdefault("version", "HTTP/1.1")
    return result


def header_string(value: Any) -> str:
    """Mirror go-ftw's scalar-to-header text conversion without float loss."""
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (str, int, float)):
        return str(value)
    raise FixtureError(f"header value must be scalar, got {type(value).__name__}")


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
