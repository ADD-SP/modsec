#!/usr/bin/env python3
"""Attach exact source-byte slices and half-open byte spans to token events."""
import argparse
import base64
import json
from pathlib import Path


def byte_offset(source: bytes, line: int, column: int) -> int:
    if line < 1 or column < 1:
        raise ValueError("Bison locations must be one-based")
    lines = source.splitlines(keepends=True)
    if line > len(lines):
        if line == len(lines) + 1 and column == 1:
            return len(source)
        raise ValueError("token location exceeds source")
    offset = sum(map(len, lines[:line - 1])) + column - 1
    line_end = sum(map(len, lines[:line]))
    if offset > line_end:
        raise ValueError("token column exceeds source line")
    return offset


def decode(source: bytes, token_records: list[dict]) -> list[dict]:
    records = []
    for token in token_records:
        if token.get("kind") != "token":
            raise ValueError("unexpected observer record kind")
        start = byte_offset(source, token["line"], token["column"])
        end = byte_offset(source, token["end_line"], token["end_column"])
        if end < start:
            raise ValueError("reversed token span")
        raw = source[start:end]
        records.append({**token, "start": start, "end": end,
                        "matched_bytes_b64": base64.b64encode(raw).decode("ascii")})
    return records


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", required=True, type=Path)
    parser.add_argument("--tokens", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    source = args.source.read_bytes()
    records = [json.loads(line) for line in args.tokens.read_text(encoding="utf-8").splitlines()]
    decoded = decode(source, records)
    args.output.write_text("".join(json.dumps(record, ensure_ascii=True) + "\n" for record in decoded), encoding="utf-8")


if __name__ == "__main__":
    main()
