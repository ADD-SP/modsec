#!/usr/bin/env python3
"""Capture targeted local public-API execution/message pairs; not full equivalence."""
import argparse
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'modsecurity-regression'))
import adapt
import paired
import full_inventory


def cases(path):
    return json.loads(path.read_text())


def classify(result):
    """Require reliable completion before comparing the targeted projections."""
    if result.get('fault'):
        return 'fault'
    projections = []
    for side in ('native', 'rust'):
        entry = result.get('sides', {}).get(side, {})
        actual = entry.get('actual', {})
        if (entry.get('raw', {}).get('returncode') != 0
                or entry.get('execution_evidence', {}).get('termination') != 'all_phases_observed'
                or not isinstance(actual.get('messages'), list)
                or not isinstance(actual.get('http_code'), int)):
            return 'fault'
        projections.append((actual['http_code'], actual['messages']))
    return 'match' if projections[0] == projections[1] else 'difference'


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('output', type=Path)
    parser.add_argument('--rust', type=Path, default=Path('target/debug/modsec-reference-regression-replay'))
    parser.add_argument('--native', type=Path, default=Path('/tmp/t2896-native'))
    parser.add_argument('--inputs', type=Path, default=Path(__file__).with_name('inputs.json'))
    args = parser.parse_args()
    out = args.output
    out.mkdir()
    inputs = out / 'inputs.json'
    inputs.write_text(json.dumps(cases(args.inputs), indent=2) + '\n')
    rust, native = args.rust.resolve(), args.native.resolve()
    runner = full_inventory.IsolatedRunner(out, [rust, native])
    try:
        results = [paired.replay(record, rust, native, full=runner) for record in adapt.extract(inputs)]
        (out / 'results.jsonl').write_text(''.join(json.dumps(result) + '\n' for result in results))
        (out / 'isolation.json').write_text(json.dumps(dict(commands=runner.commands, environment_files=runner.environment_files), indent=2))
        summaries = []
        for result in results:
            summary = dict(title=result['metadata']['title'], verdict=classify(result),
                           sides={side: {key: result['sides'][side].get('actual', {}).get(key)
                                         for key in ('http_code', 'messages')}
                                  for side in ('native', 'rust')})
            summaries.append(summary)
            print(json.dumps(summary))
        (out / 'summary.json').write_text(json.dumps(summaries, indent=2) + '\n')
        return 0 if all(classify(result) == 'match' for result in results) else 1
    finally:
        runner.close()


if __name__ == '__main__':
    sys.exit(main())
