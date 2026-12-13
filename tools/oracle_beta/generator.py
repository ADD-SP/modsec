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


VARIABLES = ("ARGS", "ARGS_NAMES", "REQUEST_HEADERS", "REQUEST_METHOD", "REQUEST_URI", "QUERY_STRING")
OPERATORS = ("@beginsWith", "@contains", "@endsWith", "@streq", "@containsWord", "@rx")
TRANSFORMS = ("lowercase", "trim", "compressWhitespace", "none")


@dataclass(frozen=True)
class Case:
    seed: int
    ordinal: int
    rule: str
    transaction: dict[str, str]
    features: tuple[str, ...]


def make_case(rng: random.Random, seed: int, ordinal: int) -> Case:
    variable = rng.choice(VARIABLES)
    operator = rng.choice(OPERATORS)
    transform = rng.choice(TRANSFORMS)
    # Keep payloads benign and local; regex metacharacters are intentionally absent.
    value = rng.choice(("alpha", "beta", "GET", "/local", "sample value"))
    target = variable if variable not in ("ARGS", "ARGS_NAMES", "REQUEST_HEADERS") else f"{variable}:{rng.choice(('q', 'x-test'))}"
    actions = f"id:{100000 + ordinal},phase:1,pass,nolog,t:{transform}"
    rule = f'SecRule {target} "{operator} {value}" "{actions}"'
    tx = {"REQUEST_METHOD": "GET", "REQUEST_URI": "/local", "ARGS:q": value, "REQUEST_HEADERS:X-Test": "sample"}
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
