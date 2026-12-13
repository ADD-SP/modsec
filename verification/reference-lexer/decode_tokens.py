#!/usr/bin/env python3
"""Attach exact source-byte slices and half-open byte spans to token events."""
import argparse
import base64
import json
from pathlib import Path
import sys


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


def decode(source: bytes, token_records: list[dict], scanner_records: list[dict] = ()) -> list[dict]:
    if not token_records:
        raise ValueError("token observation stream is empty")
    # Validate the entire capture before associating any record. Invalid
    # unselected matches are still corrupted evidence and must fail closed.
    for match in scanner_records:
        if match.get("kind") != "raw_match":
            raise ValueError("unexpected scanner observation record kind")
        start, end = match.get("start"), match.get("end")
        if not isinstance(start, int) or isinstance(start, bool) or not isinstance(end, int) or isinstance(end, bool):
            raise ValueError("scanner match offsets must be integers")
        if start < 0 or end < start or end > len(source):
            raise ValueError("scanner match range exceeds source")
        try:
            scanner_raw = bytes.fromhex(match["hex"])
        except (KeyError, TypeError, ValueError) as error:
            raise ValueError("invalid scanner match hex payload") from error
        if end - start != len(scanner_raw):
            raise ValueError("scanner match range does not match its byte payload")
        if source[start:end] != scanner_raw:
            raise ValueError("scanner match bytes do not match source at reported range")
    records = []
    for token in token_records:
        if token.get("kind") != "token":
            raise ValueError("unexpected observer record kind")
        start = byte_offset(source, token["line"], token["column"])
        end = byte_offset(source, token["end_line"], token["end_column"])
        if end < start:
            raise ValueError("reversed token span")
        location_raw = source[start:end]
        correlated = []
        for match in scanner_records:
            if match["start"] < end and start < match["end"]:
                correlated.append(match)
        exact_matches = [match for match in correlated if match["end"] == end]
        exact = exact_matches[-1] if exact_matches else None
        if scanner_records and exact is None and token["symbol"] != "end of file":
            raise ValueError("no scanner match ends at parser token boundary")
        if exact is not None:
            start = exact["start"]
            raw = source[start:end]
            if raw != bytes.fromhex(exact["hex"]):
                raise ValueError("selected scanner token bytes do not match source at reported range")
        elif token["symbol"] == "end of file":
            start = end
            raw = b""
        else:
            raw = location_raw
        records.append({**token, "start": start, "end": end,
                        "matched_bytes_b64": base64.b64encode(raw).decode("ascii"),
                        "scanner_matches": correlated,
                        "exact_scanner_match": exact})
    return records


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", required=True, type=Path)
    parser.add_argument("--tokens", required=True, type=Path)
    parser.add_argument("--matches", type=Path, help="raw Flex match JSONL stream")
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    source = args.source.read_bytes()
    records = [json.loads(line) for line in args.tokens.read_text(encoding="utf-8").splitlines()]
    matches = ([json.loads(line) for line in args.matches.read_text(encoding="utf-8").splitlines()]
               if args.matches else [])
    try:
        decoded = decode(source, records, matches)
    except (ValueError, KeyError, TypeError) as error:
        # Keep malformed observations machine-distinguishable from process
        # failures; never emit a partial normalized capture.
        print(json.dumps({"kind": "observation_error", "message": str(error)},
                         ensure_ascii=True), file=sys.stderr)
        raise SystemExit(2)
    args.output.write_text("".join(json.dumps(record, ensure_ascii=True) + "\n" for record in decoded), encoding="utf-8")


if __name__ == "__main__":
    main()
