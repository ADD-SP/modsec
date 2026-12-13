#!/usr/bin/env python3
"""Extract alternative counts from the official Bison grammar reproducibly."""
import argparse
import json
import re
from pathlib import Path

START = "input"
END = "void yy::seclang_parser::error"
# These source families have hand-written derivation witnesses. This is a
# production-level claim only; it does not imply alternative-level coverage.
WITNESSED = {"input", "line", "expression", "variables", "variables_may_be_quoted",
             "variables_pre_process", "var", "op", "op_before_init",
             "run_time_string", "actions", "actions_may_quoted", "act",
             "setvar_action", "audit_log"}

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
              "productions": {name: {"alternatives": len(items), "generator_mapping": "production-witness-subset" if name in WITNESSED else None,
                                      "coverage_class": CLASS.get(name, "UNCLASSIFIED"),
                                      "source_alternatives": items}
                              for name, items in rules.items()},
              "mapped_productions": sorted(set(rules) & WITNESSED),
              "classified_productions": sorted(name for name in rules if CLASS.get(name)),
              "reachability": {name: {"source_alternatives": len(items),
                                      "mapped": name in WITNESSED,
                                      "status": "production-witness-subset-not-alternative-complete" if name in WITNESSED else "inventory-only"}
                               for name, items in rules.items()}}
    result = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output == "-":
        print(result, end="")
    else:
        Path(args.output).write_text(result, encoding="utf-8")

if __name__ == "__main__":
    main()
