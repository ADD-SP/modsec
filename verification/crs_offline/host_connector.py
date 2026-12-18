#!/usr/bin/env python3
"""Pure model of the pinned nginx connector's intervention disposition.

This is a local adapter decision, not an HTTP server or engine observation.
"""
from __future__ import annotations

from dataclasses import dataclass
from typing import Mapping


@dataclass(frozen=True)
class ConnectorDisposition:
    """Connector action after ModSecurity reports an intervention."""

    action: str  # pass, respond, redirect, or fault
    status: int | None = None
    location: str | None = None
    fault: str | None = None


def process_intervention(
    intervention: Mapping[str, object] | None,
    *,
    headers_sent: bool = False,
    context_available: bool = True,
) -> ConnectorDisposition:
    """Map the nginx connector's documented C path without mutating a host.

    No intervention passes through. A URL intervention returns its status and
    Location unless response headers were already sent. A non-200 status
    intervention responds with that status; status 200 alone is non-disruptive.
    """
    if not context_available:
        return ConnectorDisposition("fault", fault="transaction_context_unavailable")
    if intervention is None:
        return ConnectorDisposition("pass")
    url = intervention.get("url")
    status = intervention.get("status", 200)
    if isinstance(status, bool) or not isinstance(status, int) or not 100 <= status <= 599:
        return ConnectorDisposition("fault", fault="invalid_intervention_status")
    if url is not None:
        if not isinstance(url, str) or not url:
            return ConnectorDisposition("fault", fault="invalid_intervention_url")
        if headers_sent:
            return ConnectorDisposition("fault", fault="headers_already_sent")
        return ConnectorDisposition("redirect", status=status, location=url)
    if status != 200:
        if headers_sent:
            return ConnectorDisposition("fault", fault="headers_already_sent")
        return ConnectorDisposition("respond", status=status)
    return ConnectorDisposition("pass")
