#!/usr/bin/env python3
"""Recheck native predicate failures with the pristine installed REG executable.

Runs whole original files (never rewrites or slices input), in the same disposable
filesystem/network policy as complete mode. Output is independent confirmation,
not a parser of upstream pass/fail prose and not a waiver of any adapter verdict.
"""
import argparse
import json
from pathlib import Path
import full_inventory


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('results', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    records = [json.loads(line) for line in args.results.read_text().splitlines()]
    files = sorted({r['source'] for r in records if r.get('sides', {}).get('native', {}).get('assertion') == 'failed'})
    binary = full_inventory.SOURCE/'test/.libs/regression_tests'
    runner = full_inventory.IsolatedRunner(args.output, [binary])
    results = []
    try:
        for source in files:
            command = [str(binary), 'test-cases/regression/' + source]
            child = runner.run(source, 'upstream', command, capture_output=True, text=True, timeout=30)
            results.append(dict(source=source, command=command, returncode=child.returncode, stdout=child.stdout, stderr=child.stderr))
        (args.output/'results.json').write_text(json.dumps(results, indent=2)+'\n')
        (args.output/'isolation.json').write_text(json.dumps(runner.commands, indent=2)+'\n')
    finally:
        runner.close()


if __name__ == '__main__':
    main()
