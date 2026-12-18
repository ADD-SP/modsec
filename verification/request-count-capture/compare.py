"""Bounded author replay, not a reviewed formal-random verifier."""
import sys
from pathlib import Path

PREFIX = ('TX|', 'CALL|', 'KEEP|', 'TXREAD|', 'IDENTITY|', 'META|')


def observations(text):
    # Native interleaves metadata with retained records; Rust emits it afterward.
    rows = [line for line in text.splitlines() if line.startswith(PREFIX)]
    return ([line for line in rows if not line.startswith('META|')],
            [line for line in rows if line.startswith('META|')])


def compare(native, rust, transactions, rejected=False):
    if rejected:
        # Wording and internal error offsets are not compatibility requirements.
        return (native.startswith('LOAD|ERR|') and rust.startswith('LOAD|ERR|')
                and 'TX|' not in native and 'TX|' not in rust)
    if not native.startswith('LOAD|OK\n') or not rust.startswith('LOAD|OK\n'):
        return False
    # Fail closed on newly emitted fields rather than silently discarding them.
    for text, allowed in [(native, PREFIX + ('LOAD|', 'P1RET|', 'P2RET|', 'INTERVENTION|', 'REASON|')),
                          (rust, PREFIX + ('LOAD|', 'P1|', 'P2|'))]:
        if any(not line.startswith(allowed) for line in text.splitlines()):
            return False
    if observations(native) != observations(rust):
        return False
    for text, phases in [(native, ('P1RET|1', 'P2RET|1', 'INTERVENTION|0|0|0')),
                         (rust, ('P1|Ok(Continue)', 'P2|Ok(Continue)'))]:
        lines = text.splitlines()
        if sum(line.startswith('TX|') for line in lines) != transactions:
            return False
        if any(lines.count(phase) != transactions for phase in phases):
            return False
    return True


def main(root):
    inputs = Path(__file__).parent / 'inputs'
    transactions = len((inputs / 'uris.txt').read_text().splitlines())
    expected = {f'{p.stem}.{mode}.native.out' for p in inputs.glob('*.conf')
                for mode in ('form', 'query')}
    files = {p.name for p in root.glob('*.native.out')}
    assert files == expected, (files - expected, expected - files)
    failed = []
    for name in sorted(expected):
        native = (root / name).read_text()
        rust = (root / name.replace('.native.', '.rust.')).read_text()
        if not compare(native, rust, transactions, name.startswith('invalid.')):
            failed.append(name)
    print(f'{len(expected)} file pairs; {(len(expected)-2)*transactions} transactions; '
          f'2 load-rejection pairs; differences: {failed}')
    return bool(failed)


if __name__ == '__main__':
    good = 'LOAD|OK\nTX|0|/\n'
    n = good + 'P1RET|1\nP2RET|1\nINTERVENTION|0|0|0\nKEEP|1|2|msg|0\n'
    r = good + 'P1|Ok(Continue)\nP2|Ok(Continue)\nKEEP|1|2|msg|0\n'
    assert compare(n, r, 1)
    assert not compare(n, r.replace('|msg|0', '|msg|1'), 1)
    assert not compare(n, r.replace('P2|Ok(Continue)', 'P2|Err(error)'), 1)
    assert not compare(n, r.replace('TX|0|/', 'TX|1|/'), 1)
    assert compare('LOAD|ERR|native reason', 'LOAD|ERR|Rust reason', 0, True)
    assert not compare('LOAD|ERR|reason', 'LOAD|OK\n', 0, True)
    capture_n = n + 'CALL|2|msg|1|1|1\nTXREAD|1|1\n'
    capture_r = r + 'CALL|2|msg|1|1|1\nTXREAD|1|1\n'
    assert compare(capture_n, capture_r, 1)
    assert not compare(capture_n, capture_r + 'UNSUPPORTED|field\n', 1)
    assert not compare(capture_n, capture_r.replace('msg|1|1|1', 'msg|1||'), 1)
    assert not compare(capture_n, capture_r.replace('TXREAD|1|1', 'TXREAD|1|'), 1)
    if sys.argv[1:] == ['--self-test']:
        print('Comparator known-answer controls passed')
    else:
        sys.exit(main(Path(sys.argv[1])))
