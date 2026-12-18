#!/usr/bin/env python3
"""Source-backed connection facts for the pinned local CRS nginx host.

This is a static compatibility model, not a socket simulator. It deliberately
keeps values supplied by an original FTW input separate from values allocated
by the host at connect time. Unknown socket addresses must not be guessed.
"""
from __future__ import annotations

from dataclasses import dataclass
from typing import Mapping


@dataclass(frozen=True)
class Fact:
    value: str | int | None
    source: str
    certainty: str  # fixture, default, configured, dynamic, or unbound


@dataclass(frozen=True)
class ConnectionFacts:
    remote_addr: Fact
    remote_port: Fact
    server_addr: Fact
    server_port: Fact
    server_name: Fact
    configured_server_name: Fact
    request_host: Fact
    request_scheme: Fact
    request_protocol: Fact

    def as_mapping(self) -> dict[str, Fact]:
        return {name: getattr(self, name) for name in self.__dataclass_fields__}


def _header(input_data: Mapping[str, object], name: str) -> str | None:
    ordered = input_data.get("ordered_headers")
    if ordered is not None:
        if not isinstance(ordered, list):
            raise ValueError("ordered_headers must be a list")
        values = []
        for item in ordered:
            if isinstance(item, Mapping):
                key, value = item.get("name"), item.get("value")
            elif isinstance(item, (list, tuple)) and len(item) == 2:
                key, value = item
            else:
                raise ValueError("ordered header must be a name/value pair")
            if not isinstance(key, str) or not isinstance(value, str):
                raise ValueError("header name and value must be text")
            if key.casefold() == name.casefold():
                values.append(value)
        if len(values) > 1:
            raise ValueError("multiple Host fields require nginx parser semantics")
        return values[0] if values else None
    headers = input_data.get("headers") or {}
    if not isinstance(headers, Mapping):
        raise ValueError("headers must be a mapping")
    matches = [value for key, value in headers.items()
               if isinstance(key, str) and key.casefold() == name.casefold()]
    if any(not isinstance(value, str) for value in matches):
        raise ValueError("header values must be text")
    if len(matches) > 1:
        raise ValueError("multiple Host fields require nginx parser semantics")
    return matches[0] if matches else None


def connection_facts(input_data: Mapping[str, object], *,
                     server_port: int | None = None,
                     server_name: str = "localhost") -> ConnectionFacts:
    """Describe request and peer facts established by a local FTW fixture.

    `server_port` and the fallback `server_name` come from the pinned nginx
    declaration, not the FTW destination port. The connector selects a
    non-empty request Host as ModSecurity's request hostname; that effective
    `server_name` is kept separate from the configured fallback. The connector gets
    remote/local socket addresses and ports from accepted connection state;
    those are runtime-assigned and remain unbound in an offline model.
    """
    if not isinstance(input_data, Mapping):
        raise ValueError("input must be a mapping")
    if server_port is not None and (isinstance(server_port, bool) or
                                    not isinstance(server_port, int) or
                                    not 1 <= server_port <= 65535):
        raise ValueError("server_port must be a valid TCP port")
    if not isinstance(server_name, str) or not server_name:
        raise ValueError("server_name must be non-empty text")
    host = _header(input_data, "Host")
    protocol = input_data.get("protocol", "http")
    if protocol is None:
        protocol = "http"
    if not isinstance(protocol, str):
        raise ValueError("protocol must be text")
    version = input_data.get("version", "HTTP/1.1")
    if version is None:
        version = "HTTP/1.1"
    if not isinstance(version, str):
        raise ValueError("version must be text")
    return ConnectionFacts(
        remote_addr=Fact(None, "nginx accepted connection peer address", "unbound"),
        remote_port=Fact(None, "nginx accepted connection peer port", "unbound"),
        server_addr=Fact(None, "nginx local socket address", "unbound"),
        server_port=Fact(server_port, "nginx listen socket configuration", "configured"),
        server_name=Fact(None if host is not None else server_name,
                         "nginx-parsed Host selected by connector; parser projection unmodeled; otherwise nginx server_name",
                         "dynamic" if host is not None else "configured"),
        configured_server_name=Fact(server_name, "nginx server_name configuration", "configured"),
        request_host=Fact(host, "original FTW Host header (absence preserved)", "fixture"),
        request_scheme=Fact(protocol, "original FTW protocol field/default", "fixture" if input_data.get("protocol") is not None else "default"),
        request_protocol=Fact(version, "original FTW version field/default", "fixture" if input_data.get("version") is not None else "default"),
    )
