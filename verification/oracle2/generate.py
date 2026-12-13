#!/usr/bin/env python3
"""Deterministic synthetic ModSecurity rule and transaction generator."""
from __future__ import annotations

import argparse
import json
import random
import sys
from typing import Any

VARS = ("ARGS", "ARGS_GET", "ARGS_POST", "REQUEST_HEADERS", "REQUEST_METHOD", "REQUEST_URI", "REMOTE_ADDR")
OPS = (("@rx", r"^/oracle[0-9]+$"), ("@streq", "oracle"), ("@contains", "needle"), ("@beginsWith", "/oracle"))
TX = ("lowercase", "uppercase", "urlDecode", "none")
ACTIONS = ("pass", "deny", "log", "capture")


def make_case(rng: random.Random, index: int, invalid: bool = False) -> dict[str, Any]:
    """Build one grammar-derived rule with a matching isolated synthetic request."""
    variable = rng.choice(VARS)
    op, operand = rng.choice(OPS)
    transform = rng.choice(TX)
    action = rng.choice(ACTIONS)
    rid = 900000 + index
    target = f"/oracle{rng.randrange(1000)}"
    if op == "@streq":
        value = "oracle"
        target = "/oracle"
    elif op == "@contains":
        value = f"xneedle{index}"
    else:
        value = target
    if variable in ("ARGS", "ARGS_GET", "ARGS_POST"):
        varspec = f"{variable}:q"
        txval = value.lower() if transform == "lowercase" else value.upper() if transform == "uppercase" else value
        txval = txval.replace("needle", "needle")
        request: dict[str, Any] = {"method": "GET", "uri": "/", "args": {"q": txval}}
    elif variable == "REQUEST_HEADERS":
        varspec = "REQUEST_HEADERS:X-Oracle"
        request = {"method": "GET", "uri": "/", "headers": {"X-Oracle": value}}
    elif variable == "REQUEST_METHOD":
        varspec = variable
        value, request = "GET", {"method": "GET", "uri": "/"}
        op, operand, transform = "@streq", "GET", "none"
    elif variable == "REQUEST_URI":
        varspec = variable
        value, request = target, {"method": "GET", "uri": target}
    else:
        varspec = variable
        value, request = "127.0.0.1", {"method": "GET", "uri": "/", "remote_addr": "127.0.0.1"}
        op, operand, transform = "@streq", value, "none"
    # Escape quoted strings using the rule language's backslash convention.
    escaped = operand.replace("\\", "\\\\").replace('"', '\\"')
    acts = [action, f"id:{rid}", "phase:1", "t:none" if transform == "none" else f"t:{transform}"]
    rule = f'SecRule "{varspec}" "{op} {escaped}" "{", ".join(acts)}"'
    if invalid:
        # Grammar-aware mutation: retain all surrounding syntax but damage one token.
        rule = rule.replace("SecRule", "SecRulx", 1)
    return {"id": f"oracle2-{index}", "rules": rule + "\n", "config": {"rules": "inline"}, "transactions": [request], "expected_mutation": "invalid-directive" if invalid else None}


def generate(seed: int, count: int, invalid_rate: float = 0.15) -> list[dict[str, Any]]:
    if count < 0 or not 0 <= invalid_rate <= 1:
        raise ValueError("count must be nonnegative and invalid_rate in [0, 1]")
    rng = random.Random(seed)
    result = [make_case(rng, i, rng.random() < invalid_rate) for i in range(count)]
    # Stable de-duplication while retaining generation order.
    seen: set[str] = set()
    return [case for case in result if not (key := json.dumps(case, sort_keys=True)) in seen and not seen.add(key)]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seed", type=int, required=True)
    parser.add_argument("--count", type=int, default=100)
    parser.add_argument("--invalid-rate", type=float, default=0.15)
    parser.add_argument("--output", default="-")
    args = parser.parse_args()
    try:
        cases = generate(args.seed, args.count, args.invalid_rate)
    except ValueError as exc:
        parser.error(str(exc))
    stream = sys.stdout if args.output == "-" else open(args.output, "w", encoding="utf-8")
    with stream:
        json.dump({"generator": "oracle2-grammar-v1", "seed": args.seed, "requested": args.count, "unique": len(cases), "cases": cases}, stream, indent=2)
        stream.write("\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
