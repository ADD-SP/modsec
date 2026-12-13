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

# A production is not considered covered merely because it exists in the
# grammar.  These labels make the unsupported source surface explicit.
CLASS = {
    "input": "configuration-and-lines", "line": "line-separators",
    "expression": "directives-and-rules", "variables": "variable-list",
    "variables_may_be_quoted": "target-list-context", "variables_pre_process": "variable-preprocessing",
    "var": "variable-terminals", "op": "operator-context", "op_before_init": "operator-terminals",
    "run_time_string": "runtime-strings", "actions": "action-list-context",
    "actions_may_quoted": "action-list-context", "act": "action-terminals",
    "setvar_action": "setvar-subgrammar", "audit_log": "audit-log-subgrammar",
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
            raw = "\n".join(body)
            alternatives = []
            for item in re.split(r"(?m)^\s*\|\s*", raw):
                item = re.sub(r";\s*$", "", item.strip())
                if item:
                    alternatives.append(" ".join(item.split()))
            rules[current] = alternatives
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
              "alternative_count": sum(map(len, rules.values())),
              "productions": {name: {"alternatives": len(items), "generator_mapping": EXPANDED.get(name),
                                      "coverage_class": CLASS.get(name, "UNCLASSIFIED"),
                                      "source_alternatives": items}
                              for name, items in rules.items()},
              "mapped_productions": sorted(set(rules) & EXPANDED.keys()),
              "classified_productions": sorted(name for name in rules if CLASS.get(name)),
              "reachability": {name: {"source_alternatives": len(items),
                                      "mapped": name in EXPANDED,
                                      "status": "sampled-subset" if name in EXPANDED else "inventory-only"}
                               for name, items in rules.items()}}
    result = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output == "-":
        print(result, end="")
    else:
        Path(args.output).write_text(result, encoding="utf-8")

if __name__ == "__main__":
    main()
