"""Materialize fixture response observations from the pinned local host model.

This is an offline model only: it never opens a connection or claims a wire-level
observation. Unsupported and malformed inputs remain explicit and fail closed.
"""
from __future__ import annotations

from dataclasses import dataclass
from typing import Mapping

from host_response import plan_stage


@dataclass(frozen=True)
class MaterializedResponse:
    status: int | None
    body: bytes | None
    headers: tuple[tuple[str, str], ...] | None
    source: str
    unsupported: tuple[str, ...] = ()
    errors: tuple[str, ...] = ()


def materialize_response(stage: Mapping[str, object]) -> MaterializedResponse:
    """Return the locally representable upstream response or a fail-closed result.

    Explicit FTW status/header/body fields are honored. The absent-override
    ordinary endpoint is Albedo's empty 200. Dynamic endpoints, transport
    generated header values/order, and wire framing are deliberately not
    inferred. A malformed response has no fabricated status or body.
    """
    plan = plan_stage(stage)
    if plan.response is None:
        return MaterializedResponse(None, None, None, "not-materialized",
                                    tuple(plan.unsupported), tuple(plan.faults))
    response = plan.response
    unsupported = list(plan.unsupported)
    unsupported.extend(("net_http_generated_headers_exact_values_and_order",
                        "nginx_proxy_generated_or_normalized_headers_exact_values_and_order",
                        "wire_framing_connection_and_date_timing"))
    source = ("albedo-0.3.0:server.handleDefault/non-reflection"
              if response.source == "albedo-default" else response.source)
    return MaterializedResponse(response.status, response.body, response.headers,
                                source, tuple(unsupported), tuple(plan.faults))


# Kept as a compatibility alias for existing callers; unlike the former
# implementation this honors explicit response overrides and fails closed.
materialize_default_response = materialize_response
