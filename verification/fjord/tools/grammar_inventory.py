#!/usr/bin/env python3
"""Extract alternative counts from the official Bison grammar reproducibly."""
import argparse
import json
import re
from pathlib import Path

START = "input"
END = "void yy::seclang_parser::error"
EXPANDED = {
    "variables_may_be_quoted": "recursive target-list variants (var, PIPE var, exclusions, counts)",
    "op": "positive/negative initialized operator and runtime regex",
    "op_before_init": "operator terminals and argument-bearing operators",
    "actions_may_quoted": "single and comma-list action expansions",
    "actions": "quoted and unquoted action list",
    "expression": "selected SecRule, SecAction and SecMarker forms",
    "line": "expression",
}

def extract(path):
    text = Path(path).read_text(encoding="utf-8")
    section = text.split("%%", 2)[1].split(END, 1)[0]
    rules = {}
    current = None
    body = []
    for line in section.splitlines():
        production = re.match(r"^([a-zA-Z_][a-zA-Z_0-9]*)\s*:\s*(.*)$", line)
        if production:
            current, first = production.groups()
            body = [first]
            continue
        if current is None:
            continue
        body.append(line)
        if line.strip() == ";":
            rules[current] = len(re.findall(r"(?m)^\s*\|", "\n".join(body))) + 1
            current = None
    if START not in rules:
        raise ValueError("Bison grammar start production not found")
    return rules

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("grammar", nargs="?", default="/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy")
    parser.add_argument("--output", default="-")
    args = parser.parse_args()
    rules = extract(args.grammar)
    report = {"source": str(Path(args.grammar)), "production_count": len(rules),
              "alternative_count": sum(rules.values()),
              "productions": {name: {"alternatives": count, "generator_mapping": EXPANDED.get(name)}
                              for name, count in rules.items()},
              "mapped_productions": sorted(set(rules) & EXPANDED.keys())}
    result = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output == "-":
        print(result, end="")
    else:
        Path(args.output).write_text(result, encoding="utf-8")

if __name__ == "__main__":
    main()
