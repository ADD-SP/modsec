"""Bounded author comparison; not a formal-random verification tool."""
import argparse
import importlib.util
from pathlib import Path

shared = Path(__file__).parents[1] / 'regex-count-admission' / 'compare.py'
spec = importlib.util.spec_from_file_location('count_comparison', shared)
comparison = importlib.util.module_from_spec(spec)
spec.loader.exec_module(comparison)

OUTSTANDING = {'rounds', 'rounds-first', 'rounds-last', 'string-rounds', 'numeric-rounds'}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('root', type=Path)
    parser.add_argument('--include-outstanding', action='store_true')
    args = parser.parse_args()
    inputs = Path(__file__).parent / 'inputs'
    cases = {p.stem for p in inputs.glob('*.conf')}
    assert {p.name.removesuffix('.native.out') for p in args.root.glob('*.native.out')} == cases
    mismatches, checked, rejected = [], 0, 0
    for case in sorted(cases):
        native = (args.root / f'{case}.native.out').read_text()
        rust = (args.root / f'{case}.rust.out').read_text()
        rejection = case.startswith('invalid-')
        equal = comparison.compare(native, rust, 3, rejection)
        if case in OUTSTANDING:
            # The complete replay must continue reporting these unresolved load
            # differences, not disguise them as passing capture regressions.
            print(f'OUTSTANDING {case}: {"equal" if equal else "different"}')
            if args.include_outstanding and not equal:
                mismatches.append(case)
            continue
        checked += 1
        rejected += rejection
        if not equal:
            mismatches.append(case)
    print(f'{checked} scoped file pairs; {(checked-rejected)*3} transactions; '
          f'{rejected} rejection pairs; differences: {mismatches}')
    return bool(mismatches)


if __name__ == '__main__':
    assert comparison.compare('LOAD|ERR|native', 'LOAD|ERR|rust', 0, True)
    assert not comparison.compare('LOAD|ERR|native', 'LOAD|OK\n', 0, True)
    raise SystemExit(main())
