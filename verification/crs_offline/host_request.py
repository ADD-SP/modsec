"""Map decoded FTW input to its effective local request values.

Defaults and ordered-header construction are pinned to go-ftw 2.3.0's
``test/defaults.go``. This module never resolves or contacts the destination.
"""
from __future__ import annotations

from dataclasses import dataclass
from typing import Any, Mapping


@dataclass(frozen=True)
class EffectiveRequest:
    method: str
    uri: str
    version: str
    protocol: str
    dest_addr: str
    port: int
    headers: tuple[tuple[str, str], ...]
    body: bytes
    present: frozenset[str]


def map_request(source: Mapping[str, Any]) -> EffectiveRequest:
    """Apply FTW 2.3.0 defaults while retaining source-field presence.

    ``ordered_headers`` is authoritative when present, including an empty
    list. The legacy ``headers`` mapping is accepted in insertion order.
    """
    if not isinstance(source, Mapping):
        raise ValueError("request input must be a mapping")
    def text(name: str, default: str) -> str:
        value = source.get(name, default)
        if not isinstance(value, str):
            raise ValueError(f"{name} must be text")
        return value

    port = source.get("port", 80)
    if isinstance(port, bool) or not isinstance(port, int) or not 0 <= port <= 65535:
        raise ValueError("port must be an integer between 0 and 65535")
    if "ordered_headers" in source:
        raw_headers = source["ordered_headers"]
        if not isinstance(raw_headers, list):
            raise ValueError("ordered_headers must be a list")
        headers = []
        for item in raw_headers:
            if isinstance(item, Mapping):
                name, value = item.get("name"), item.get("value")
            elif isinstance(item, (list, tuple)) and len(item) == 2:
                name, value = item
            else:
                raise ValueError("ordered header must be a name/value pair")
            if not isinstance(name, str) or not isinstance(value, str):
                raise ValueError("header name and value must be text")
            headers.append((name, value))
    else:
        raw_headers = source.get("headers", {})
        if not isinstance(raw_headers, Mapping) or any(
            not isinstance(k, str) or not isinstance(v, str) for k, v in raw_headers.items()
        ):
            raise ValueError("headers must be a text mapping")
        headers = list(raw_headers.items())
    body_key = "data" if "data" in source else "body"
    body_value = source.get(body_key, "")
    if not isinstance(body_value, str):
        raise ValueError("request body must be decoded text")
    return EffectiveRequest(
        method=text("method", "GET"), uri=text("uri", "/"),
        version=text("version", "HTTP/1.1"), protocol=text("protocol", "http"),
        dest_addr=text("dest_addr", "localhost"), port=port,
        headers=tuple(headers), body=body_value.encode("utf-8"),
        present=frozenset(source),
    )
