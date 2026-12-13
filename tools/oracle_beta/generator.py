#!/usr/bin/env python3
"""Deterministic, dependency-free SecLang rule generator for local compatibility tests.

This deliberately implements a documented grammar subset; it does not claim to
replace the ModSecurity v3.0.17 parser or its complete grammar.
"""
from __future__ import annotations

import argparse
import json
import random
import sys
from dataclasses import asdict, dataclass


OPERATORS = ("@beginsWith", "@contains", "@endsWith", "@streq", "@containsWord", "@rx")
TRANSFORMS = ("lowercase", "trim", "compressWhitespace", "none")


@dataclass(frozen=True)
class Case:
    seed: int
    ordinal: int
    rule: str
    transaction: dict[str, object]
    features: tuple[str, ...]


def make_case(rng: random.Random, seed: int, ordinal: int) -> Case:
    # Select a target and its backing synthetic value together. This guarantees
    # every generated rule has a concrete local input for its comparison.
    target, variable, value = rng.choice((
        ("REQUEST_METHOD", "REQUEST_METHOD", "GET"),
        ("REQUEST_URI", "REQUEST_URI", "/local"),
        ("QUERY_STRING", "QUERY_STRING", "q=alpha"),
        ("ARGS:q", "ARGS", "alpha"),
        ("ARGS_NAMES", "ARGS_NAMES", "q"),
        ("REQUEST_HEADERS:X-Test", "REQUEST_HEADERS", "sample"),
    ))
    operator = rng.choice(OPERATORS)
    transform = rng.choice(TRANSFORMS)
    # The rule operand is chosen in the post-transformation domain so paired
    # cases remain reflexive (e.g. lowercase(GET) compares against get).
    operand = value.lower() if transform == "lowercase" else value
    # Keep payloads benign and local; regex metacharacters are intentionally absent.
    actions = f"id:{100000 + ordinal},phase:1,pass,nolog,t:{transform}"
    rule = f'SecRule {target} "{operator} {operand}" "{actions}"'
    # Model collections as collections rather than flattening them into fake
    # scalar variable names: ARGS_NAMES is the set of argument names, while
    # ARGS maps those names to their values.
    tx: dict[str, object] = {
        "REQUEST_METHOD": "GET",
        "REQUEST_URI": "/local",
        "QUERY_STRING": "q=alpha",
        "ARGS": {"q": "alpha"},
        "ARGS_NAMES": ["q"],
        "REQUEST_HEADERS": {"X-Test": "sample"},
    }
    return Case(seed, ordinal, rule, tx, (variable, operator, transform))


def generate(seed: int, count: int):
    if count < 0:
        raise ValueError("count must be non-negative")
    rng = random.Random(seed)
    for ordinal in range(count):
        yield make_case(rng, seed, ordinal)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seed", type=int, required=True)
    parser.add_argument("--count", type=int, default=1)
    parser.add_argument("--format", choices=("jsonl", "rules"), default="jsonl")
    args = parser.parse_args(argv)
    try:
        for case in generate(args.seed, args.count):
            if args.format == "rules":
                print(case.rule)
            else:
                print(json.dumps(asdict(case), ensure_ascii=True, sort_keys=True))
    except (ValueError, BrokenPipeError) as exc:
        print(f"generator: {exc}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
