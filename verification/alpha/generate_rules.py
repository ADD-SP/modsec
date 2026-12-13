#!/usr/bin/env python3
"""Deterministic, grammar-informed SecLang rule case generator.

This standalone tool uses only Python's standard library and never executes generated rules.
Its productions and token families are transcribed from ModSecurity v3.0.17's
src/parser/seclang-parser.yy and seclang-scanner.ll; see README for scope.
"""

from __future__ import annotations

import argparse
import json
import random
import sys
from dataclasses import asdict, dataclass
from collections.abc import Iterator


VARIABLES = ("REQUEST_METHOD", "REQUEST_URI", "ARGS", "ARGS_NAMES", "REQUEST_HEADERS:Host", "REMOTE_ADDR")
OPERATORS = (("@rx", "^/item/[0-9]+$"), ("@contains", "alpha"), ("@streq", "GET"), ("@eq", "7"), ("@beginsWith", "/"))
TRANSFORMATIONS = ("lowercase", "urlDecode", "trim", "compressWhitespace", "none")
ACTIONS = ("phase:1", "phase:2", "pass", "log", "nolog", "capture", "t:none", "t:lowercase", "id:100001", "msg:'alpha synthetic rule'")


@dataclass(frozen=True)
class Case:
    index: int
    mode: str
    rule: str


def quote_operand(value: str) -> str:
    # These catalog operands contain no quote; keeping a single quoting routine makes
    # the grammar's quoted run_time_string form explicit and testable.
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"') + '"'


def valid_rule(rng: random.Random, index: int) -> str:
    variable = rng.choice(VARIABLES)
    operator, operand = rng.choice(OPERATORS)
    # This bounded generator currently emits standalone SecRule expressions.
    actions = [rng.choice(ACTIONS[:6]), rng.choice(ACTIONS[6:9]), rng.choice(ACTIONS[9:])]
    if "phase:" not in actions[0]:
        actions[0] = rng.choice(("phase:1", "phase:2"))
    actions = list(dict.fromkeys(actions))
    # IDs are unique even if a fixed-ID catalog entry was selected.
    actions = [a for a in actions if not a.startswith("id:")]
    actions.append(f"id:{100001 + index}")
    return f"SecRule {variable} \"{operator} {operand}\" \"{','.join(actions)}\""


def combination_rule(index: int) -> str:
    """Select catalog entries by mixed-radix index for systematic composition."""
    n = index
    variable = VARIABLES[n % len(VARIABLES)]
    n //= len(VARIABLES)
    operator, operand = OPERATORS[n % len(OPERATORS)]
    n //= len(OPERATORS)
    transformation = TRANSFORMATIONS[n % len(TRANSFORMATIONS)]
    n //= len(TRANSFORMATIONS)
    phase = ("phase:1", "phase:2")[n % 2]
    transform_action = "t:none" if transformation == "none" else f"t:{transformation}"
    return (f"SecRule {variable} \"{operator} {operand}\" "
            f"\"{phase},{transform_action},pass,id:{100001 + index}\"")


def mutate_rule(rng: random.Random, rule: str) -> str:
    # Deliberately small syntax mutations target scanner/parser boundaries; no payloads
    # are sent anywhere and the output is data only.
    choices = (
        lambda s: s.replace("SecRule", "SecRul", 1),
        lambda s: s.replace('"', "", 1),
        lambda s: s.replace(",", ",,", 1),
        lambda s: s + " trailing-token",
        lambda s: s.replace("@rx", "@notAnOperator", 1),
    )
    return rng.choice(choices)(rule)


def iter_cases(seed: int, count: int, mode: str) -> Iterator[Case]:
    """Yield a deterministic batch one case at a time with constant batch memory."""
    rng = random.Random(seed)
    for index in range(count):
        rule = combination_rule(index) if mode == "combinations" else valid_rule(rng, index)
        if mode == "mutations":
            rule = mutate_rule(rng, rule)
        yield Case(index=index, mode=mode, rule=rule)


def generate(seed: int, count: int, mode: str) -> list[Case]:
    """Materialize a batch for small programmatic use; CLI output is streamed."""
    return list(iter_cases(seed, count, mode))


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seed", type=int, required=True)
    parser.add_argument("--count", type=int, default=1)
    parser.add_argument("--mode", choices=("grammar", "combinations", "mutations"), default="grammar")
    parser.add_argument("--format", choices=("jsonl", "seclang"), default="jsonl")
    args = parser.parse_args(argv)
    if args.count < 0:
        parser.error("--count must be non-negative")
    for case in iter_cases(args.seed, args.count, args.mode):
        print(json.dumps(asdict(case), ensure_ascii=False, sort_keys=True) if args.format == "jsonl" else case.rule)
    return 0


if __name__ == "__main__":
    sys.exit(main())
