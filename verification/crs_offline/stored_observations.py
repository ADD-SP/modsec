"""Validate stored ordered rule-message snapshots from explicit local clients.

This protocol is deliberately separate from the public log-delivery callback.
It accepts only complete `explicit_execution` transcripts and binds each final
stage snapshot to the same ordered message records and transaction token.
"""
from __future__ import annotations

from typing import Any


PHASES = ("CONNECTION", "REQUEST_HEADERS", "REQUEST_BODY", "RESPONSE_HEADERS",
          "RESPONSE_BODY", "LOGGING")
REQUEST_PREFIX_PHASES = PHASES[:3]


class ObservationError(ValueError):
    """Malformed, incomplete, or misassociated stored-channel evidence."""


def parse_stored_snapshots(raw: bytes, producer: str, expected_count: int) -> list[dict[str, Any]]:
    """Parse complete explicit-client observations without falling back to callbacks."""
    if producer not in {"rust", "native"} or type(expected_count) is not int or expected_count < 1:
        raise ObservationError("invalid producer or transaction count")
    try:
        text = raw.decode("utf-8", errors="strict")
    except UnicodeDecodeError as error:
        raise ObservationError("transcript is not UTF-8") from error
    if not text.endswith("\n") or "\r" in text:
        raise ObservationError("transcript is truncated or noncanonical")
    rows: list[dict[str, Any]] = []
    current: dict[str, Any] | None = None
    for line in text.splitlines():
        fields = line.split("\t")
        tag = fields[0]
        if tag == "TX":
            if current is not None or len(fields) != 3 or fields[1] != str(len(rows)) or not fields[2]:
                raise ObservationError("missing, duplicate, or reordered TX")
            current = {"ordinal": len(rows), "transaction_id": fields[2],
                       "phases": [], "phase_messages": {}, "snapshots": [],
                       "request_prefix": False}
        elif tag == "PHASE":
            if current is None or len(fields) != (5 if producer == "rust" else 11):
                raise ObservationError("malformed or unbound phase")
            phase = fields[3]
            position = len(current["phases"])
            if fields[1:3] != [str(current["ordinal"]), current["transaction_id"]] or \
                    position >= len(PHASES) or phase != PHASES[position]:
                raise ObservationError("phase association or order mismatch")
            if producer == "rust":
                if not bytes.fromhex(fields[4]).startswith(b"Ok("):
                    raise ObservationError("Rust phase returned an error")
            elif int(fields[4]) < 0:
                raise ObservationError("native phase returned an error")
            current["phases"].append(phase)
            current["phase_messages"][phase] = []
        elif tag == "MESSAGE":
            if current is None or len(fields) != 8 or not current["phases"]:
                raise ObservationError("malformed or unbound stored message")
            phase = fields[3]
            messages = current["phase_messages"].get(phase)
            if (fields[1:3] != [str(current["ordinal"]), current["transaction_id"]] or
                    phase != current["phases"][-1] or messages is None or
                    fields[4] != str(len(messages))):
                raise ObservationError("stored message association/order mismatch")
            try:
                rule_id = int(fields[5])
                int(fields[6])
                payload = bytes.fromhex(fields[7])
            except (ValueError, OverflowError) as error:
                raise ObservationError("malformed stored message fields") from error
            if rule_id < 0 or not payload:
                raise ObservationError("invalid stored message identifier or payload")
            messages.append(rule_id)
        elif tag == "STORED":
            if current is None or len(fields) != 6 or not current["phases"]:
                raise ObservationError("malformed or unbound stored snapshot")
            phase = fields[3]
            if (fields[1:3] != [str(current["ordinal"]), current["transaction_id"]] or
                    phase != current["phases"][-1] or phase in {row["phase"] for row in current["snapshots"]}):
                raise ObservationError("stored snapshot association/order mismatch")
            try:
                count = int(fields[4])
                ids = [] if fields[5] == "" else [int(value) for value in fields[5].split(",")]
            except (ValueError, OverflowError) as error:
                raise ObservationError("malformed stored snapshot ids") from error
            if count < 0 or count != len(ids) or any(value < 0 for value in ids):
                raise ObservationError("stored snapshot count/ids mismatch")
            if ids != current["phase_messages"][phase]:
                raise ObservationError("stored snapshot differs from ordered message records")
            current["snapshots"].append({"phase": phase, "ids": ids, "count": count})
        elif tag == "END":
            if (current is None or fields != ["END", str(current["ordinal"]), current["transaction_id"]] or
                    current["phases"] != list(PHASES) or
                    [row["phase"] for row in current["snapshots"]] != list(PHASES) or
                    current["snapshots"][-1]["ids"] != current["phase_messages"]["LOGGING"]):
                raise ObservationError("incomplete or mismatched transaction boundary")
            rows.append(current)
            current = None
        elif tag == "PREFIX_END":
            if (current is None or fields != ["PREFIX_END", str(current["ordinal"]),
                                               current["transaction_id"]] or
                    current["phases"] != list(REQUEST_PREFIX_PHASES) or
                    [row["phase"] for row in current["snapshots"]] != list(REQUEST_PREFIX_PHASES)):
                raise ObservationError("incomplete or mismatched request-prefix boundary")
            current["request_prefix"] = True
            rows.append(current)
            current = None
        elif tag in {"VERSION", "LOAD", "CONFIG", "SOURCE", "CALLBACK", "URI",
                     "ADD_REQUEST_HEADER", "APPEND_REQUEST_BODY", "ADD_RESPONSE_HEADER",
                     "APPEND_RESPONSE_BODY", "SUBMIT_REQUEST_BODY", "SUBMIT_RESPONSE_BODY",
                     "ATTACH", "TX_VALUE", "MESSAGE_BYTES", "RETAINED"}:
            continue
        else:
            raise ObservationError("unknown transcript record: " + tag)
    if current is not None or len(rows) != expected_count:
        raise ObservationError("missing, truncated, or extra transaction")
    if len({row["request_prefix"] for row in rows}) > 1:
        raise ObservationError("mixed complete and request-prefix transactions")
    return rows
