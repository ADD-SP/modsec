"""Map decoded FTW input to its effective local request values.

Defaults and ordered-header construction are pinned to go-ftw 2.3.0's
``test/defaults.go``. This module never resolves or contacts the destination.
"""
from __future__ import annotations

from dataclasses import dataclass
import re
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
    header_sources: tuple[str, ...]
    wire_headers: tuple[tuple[str, str], ...]


def map_request(source: Mapping[str, Any]) -> EffectiveRequest:
    """Apply FTW 2.3.0 defaults while retaining source-field presence.

    A non-null ``ordered_headers`` is authoritative, including an empty
    list. Go's nil slice (absent or null) falls back to legacy ``headers``;
    go-ftw 2.3.0 sorts that map's keys before constructing ordered headers.
    """
    if not isinstance(source, Mapping):
        raise ValueError("request input must be a mapping")
    def text(name: str, default: str) -> str:
        value = source.get(name, default)
        # YAML null produces zero-valued Go scalar fields; go-ftw then applies
        # the same defaults as for absent fields.
        if value is None:
            return default
        if not isinstance(value, str):
            raise ValueError(f"{name} must be text")
        return value

    port = source.get("port", 80)
    # In the pinned schema Port is a pointer: decoded YAML null leaves it nil,
    # and Input.GetPort() supplies 80. Explicit zero remains an explicit value.
    if port is None:
        port = 80
    if isinstance(port, bool) or not isinstance(port, int) or not 0 <= port <= 65535:
        raise ValueError("port must be an integer between 0 and 65535")
    if source.get("ordered_headers") is not None:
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
        raw_headers = source.get("headers")
        if raw_headers is None:
            raw_headers = {}
        if not isinstance(raw_headers, Mapping) or any(not isinstance(k, str) for k in raw_headers):
            raise ValueError("headers must be a text-keyed mapping")
        # The pinned schema is map[string]string, but we do not assert Go's
        # coercion for ambiguous YAML scalar spellings without a local probe.
        headers = [(key, _header_text(raw_headers[key])) for key in sorted(raw_headers)]
    body_key = "data" if "data" in source else "body"
    body_value = source.get(body_key, "")
    if not isinstance(body_value, str):
        raise ValueError("request body must be decoded text")
    # go-ftw 2.3.0 defaults AutocompleteHeaders to true (unless StopMagic
    # disables it). BuildRequest adds these fields before writing the request;
    # they are source-reconstructed wire headers, not nginx observations.
    autocomplete = source.get("autocomplete_headers")
    stop_magic = source.get("stop_magic")
    if autocomplete is not None and not isinstance(autocomplete, bool):
        raise ValueError("autocomplete_headers must be boolean or null")
    if stop_magic is not None and not isinstance(stop_magic, bool):
        raise ValueError("stop_magic must be boolean or null")
    if autocomplete is None:
        autocomplete = not stop_magic if stop_magic is not None else True
    sources = ["fixture"] * len(headers)
    source_headers = list(headers)
    if autocomplete:
        has = lambda name: any(key.casefold() == name.casefold() for key, _ in headers)
        if body_value and not has("Content-Type"):
            headers.append(("Content-Type", "application/x-www-form-urlencoded"))
            sources.append("go-ftw:BuildRequest")
        if not has("Connection"):
            headers.append(("Connection", "close"))
            sources.append("go-ftw:AddStandardHeaders")
        if not has("Content-Length") and (body_value or re_body_method(text("method", "GET"))):
            headers.append(("Content-Length", str(len(body_value.encode("utf-8")))))
            sources.append("go-ftw:AddStandardHeaders")
    return EffectiveRequest(
        method=text("method", "GET"), uri=text("uri", "/"),
        version=text("version", "HTTP/1.1"), protocol=text("protocol", "http"),
        dest_addr=text("dest_addr", "localhost"), port=port,
        headers=tuple(source_headers), body=body_value.encode("utf-8"),
        present=frozenset(source), header_sources=tuple(sources), wire_headers=tuple(headers),
    )


def re_body_method(method: str) -> bool:
    """Mirror go-ftw 2.3.0 methodsWithBodyRegex, including its ungrouped anchors."""
    import re

    return re.search(r"^POST|PUT|PATCH|DELETE$", method) is not None


def _header_text(value: Any) -> str:
    """Convert only scalars whose spelling survives YAML decoding exactly."""
    # The bounded parser retains lexical provenance for unquoted strings.
    # Hold YAML-resolved bool/null/non-decimal numeric forms pending a pinned
    # go-yaml schema probe; quoted counterparts remain ordinary strings.
    from yaml_subset import YamlPlainScalar
    if isinstance(value, YamlPlainScalar):
        spelling = str(value)
        lower = spelling.lower()
        # These spellings are resolved as typed scalars by common YAML
        # schemas. We deliberately hold them: the pinned Go decoder is not
        # available here to establish the exact map[string]string coercion.
        if (lower in {"true", "false", "null", "~", "yes", "no", "on", "off",
                      ".inf", "+.inf", "-.inf", ".nan"}
                or re.fullmatch(
                    r"[+-]?(?:(?:[0-9][0-9_]*)(?:\.[0-9_]*)?(?:[eE][+-]?[0-9_]+)?|"
                    r"\.[0-9_]+(?:[eE][+-]?[0-9_]+)?|0[xX][0-9a-fA-F_]+|"
                    r"0[oO][0-7_]+|0[bB][01_]+)", spelling)
                or re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}(?:[Tt ][0-9:.+-]+Z?)?", spelling)):
            raise ValueError("ambiguous unquoted YAML header scalar is held")
        return spelling
    if isinstance(value, bool):
        raise ValueError("unquoted YAML boolean header scalar is held")
    # yaml_subset retains the original plain decimal token. Plain int values
    # from other decoders have already lost lexical information, so fail closed.
    token = getattr(value, "yaml_token", None)
    if isinstance(value, int) and isinstance(token, str):
        return token
    if isinstance(value, str):
        return value
    raise ValueError("header values need an exact supported YAML scalar spelling")
