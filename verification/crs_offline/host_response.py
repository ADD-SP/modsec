#!/usr/bin/env python3
"""Pure local Albedo/FTW host response and ordered phase policy.

This models only the fixture-to-host boundary; it does not create sockets or
claim that an engine observation happened. See pinned-host records for limits.
"""
from __future__ import annotations

from dataclasses import dataclass
from typing import Mapping, Sequence


@dataclass(frozen=True)
class HostResponse:
    status: int
    headers: tuple[tuple[str, str], ...]
    body: bytes
    source: str


@dataclass(frozen=True)
class HostPlan:
    # None when malformed fixture response data could otherwise be mistaken
    # for a usable synthetic 200 response.
    response: HostResponse | None
    phases: tuple[str, ...]
    unsupported: tuple[str, ...] = ()
    faults: tuple[str, ...] = ()


def _response(stage: Mapping[str, object]) -> tuple[HostResponse | None, tuple[str, ...]]:
    """Build upstream response from explicit stage input or Albedo default."""
    supplied = any(k in stage for k in ("response_status", "response_headers", "response_body", "response_data"))
    if not supplied:
        # Albedo's ordinary catch-all writes no body/header and leaves net/http's
        # status at 200. This is an upstream response, not a WAF intervention.
        return HostResponse(200, (), b"", "albedo-default"), ()
    faults: list[str] = []
    status = stage.get("response_status")
    if isinstance(status, bool) or not isinstance(status, (int, str)):
        faults.append("response_status_missing_or_invalid")
        code = 200
    else:
        try:
            code = int(status.split(None, 1)[0] if isinstance(status, str) else status)
        except (ValueError, IndexError):
            code = 200
            faults.append("response_status_invalid")
        if not 100 <= code <= 599:
            code = 200
            faults.append("response_status_out_of_range")
    raw_headers = stage.get("response_headers", ())
    headers: list[tuple[str, str]] = []
    if isinstance(raw_headers, Mapping):
        headers.extend((str(k), str(v)) for k, v in raw_headers.items())
    elif isinstance(raw_headers, (list, tuple)):
        for pair in raw_headers:
            if not isinstance(pair, (list, tuple)) or len(pair) != 2:
                faults.append("response_headers_malformed")
                continue
            headers.append((str(pair[0]), str(pair[1])))
    else:
        faults.append("response_headers_malformed")
    body = stage.get("response_body", stage.get("response_data", ""))
    if isinstance(body, str):
        body_bytes = body.encode()
    elif isinstance(body, bytes):
        body_bytes = body
    else:
        body_bytes = b""
        faults.append("response_body_unsupported_type")
    if faults:
        return None, tuple(faults)
    return HostResponse(code, tuple(headers), body_bytes, "explicit-fixture"), ()


def plan_stage(stage: Mapping[str, object]) -> HostPlan:
    """Return host-invoked phases, preserving FTW's body and response gating.

    Request headers always precede a nonempty request-body callback. Response
    callbacks are eligible only when the fixture provides a response status;
    logging follows them. The caller must retain per-stage state and stop on
    fatal engine errors rather than treating this plan as execution evidence.
    """
    unsupported = tuple(sorted(set(stage) - {
        "method", "uri", "version", "headers", "data", "body", "dest_addr", "port",
        "response_status", "response_headers", "response_body", "response_data",
    }))
    body = stage.get("data", stage.get("body", ""))
    phases = ["REQUEST_HEADERS"]
    if isinstance(body, (str, bytes)) and body:
        phases.append("REQUEST_BODY")
    response, faults = _response(stage)
    if response is not None:
        # FTW always obtains a host response. In particular, absence of a
        # response override is not absence of an HTTP response: Albedo's
        # ordinary endpoint returns an empty 200. Keep this host result
        # separate from whether the fixture explicitly supplied response
        # fields, while still dispatching the in-process response callbacks.
        phases.append("RESPONSE_HEADERS")
        phases.append("RESPONSE_BODY")
    phases.append("LOGGING")
    return HostPlan(response, tuple(phases), unsupported, faults)


def plan_stages(stages: Sequence[Mapping[str, object]]) -> tuple[HostPlan, ...]:
    """Plan ordered independent stage transactions; never carry state forward."""
    return tuple(plan_stage(stage) for stage in stages)
