"""Source-bounded response model for the pinned Albedo default endpoint.

This deliberately does not synthesize wire headers: net/http and Nginx add
runtime-dependent metadata, and the pinned source alone does not establish its
exact observable value/order for a particular connection.
"""
from __future__ import annotations

from dataclasses import dataclass
from typing import Mapping


@dataclass(frozen=True)
class MaterializedResponse:
    status: int
    body: bytes
    headers: tuple[tuple[str, str], ...]
    source: str
    unsupported: tuple[str, ...] = ()


def materialize_default_response(stage: Mapping[str, object]) -> MaterializedResponse:
    """Materialize only Albedo ``handleDefault``'s non-reflection default.

    FTW stage response overrides, dynamic reflection, and transport-generated
    headers are unsupported, never silently treated as defaults. The known
    upstream application result is implicit HTTP 200 with an empty body and no
    application-set headers (``server.go:handleDefault``).
    """
    unsupported: list[str] = []
    if any(key in stage for key in ("response_status", "response_headers", "response_body", "response_data")):
        unsupported.append("fixture_response_override_not_default")
    if any(key in stage for key in ("response_status", "response_headers", "response_body", "response_data")):
        return MaterializedResponse(200, b"", (), "not-materialized", tuple(unsupported))
    return MaterializedResponse(
        status=200,
        body=b"",
        headers=(),
        source="albedo-0.3.0:server.handleDefault/non-reflection",
        unsupported=(
            "net_http_generated_headers_exact_values_and_order",
            "nginx_proxy_generated_or_normalized_headers_exact_values_and_order",
            "wire_framing_connection_and_date_timing",
            "dynamic_reflection_endpoints",
        ),
    )
