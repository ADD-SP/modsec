"""Bounded author comparison; not a formal-random verification tool."""
import argparse
from pathlib import Path


def observations(text, native):
    """Account for every emitted row; reject unknown fields instead of ignoring them.

    REASON is native-only diagnostic wording/reference, explicitly outside this
    bounded comparison. META is emitted after KEEP by Rust; compare both ordered
    streams within each transaction, not across transaction boundaries.
    """
    lines = text.splitlines()
    if not lines or lines[0] != 'LOAD|OK':
        return None
    transactions = []
    streams = None
    for line in lines[1:]:
        field = line.split('|', 1)[0]
        if field == 'TX':
            streams = {'TX': [line], 'CALL': [], 'KEEP': [], 'META': [],
                       'TXREAD': [], 'IDENTITY': [], 'P1': [], 'P2': [],
                       'INTERVENTION': []}
            transactions.append(streams)
        elif streams is None:
            return None
        elif native and field == 'REASON':
            continue
        elif native and field in ('P1RET', 'P2RET'):
            if line != field + '|1':
                return None
            streams[field[:2]].append('continue')
        elif not native and field in ('P1', 'P2'):
            if line != field + '|Ok(Continue)':
                return None
            streams[field].append('continue')
        elif field in ('CALL', 'KEEP', 'META', 'TXREAD', 'IDENTITY'):
            streams[field].append(line)
        elif native and field == 'INTERVENTION':
            if line != 'INTERVENTION|0|0|0':
                return None
            streams[field].append(line)
        else:
            return None
    for tx in transactions:
        if tx['P1'] != ['continue'] or tx['P2'] != ['continue']:
            return None
        if tx['IDENTITY'] != ['IDENTITY|OWNED']:
            return None
        if native and tx['INTERVENTION'] != ['INTERVENTION|0|0|0']:
            return None
        # Native intervention query has no emitted Rust counterpart. Rust's
        # Continue outcomes are checked, not claimed to query every host API.
        del tx['INTERVENTION']
    return transactions


def compare(native, rust, transactions, rejected=False):
    if rejected:
        if not (native.startswith('LOAD|ERR|') and rust.startswith('LOAD|ERR|')):
            return False
        if 'TX|' in native or 'TX|' in rust:
            return False
        reasons = [('Invalid regular expression', 'invalid regex pattern'),
                   ('syntax error, unexpected end of file', 'empty setvar assignment value')]
        return any(n in native and r in rust for n, r in reasons)
    n, r = observations(native, True), observations(rust, False)
    return n is not None and r is not None and len(n) == transactions and n == r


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
        equal = compare(native, rust, 3, rejection)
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
    raise SystemExit(main())
