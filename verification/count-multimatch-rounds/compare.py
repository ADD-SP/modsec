"""Bounded deterministic author replay; not a formal random verifier."""
import sys
from pathlib import Path


def observations(text, native):
    rows = text.splitlines()
    assert rows.pop(0) == 'LOAD|OK'
    result, metadata = [], []
    for line in rows:
        if line.startswith(('TX|', 'CALL|', 'KEEP|', 'TXREAD|', 'IDENTITY|')):
            result.append(line)
        elif line.startswith('META|'):
            metadata.append(line)
        elif native and line.startswith('REASON|'):
            # Original wording/offsets and applied-transform diagnostics are raw-only.
            pass
        elif native and line in ('P1RET|1', 'P2RET|1', 'INTERVENTION|0|0|0'):
            result.append({'P1RET|1': 'P1|Continue', 'P2RET|1': 'P2|Continue',
                           'INTERVENTION|0|0|0': 'NO_INTERVENTION'}[line])
        elif not native and line in ('P1|Ok(Continue)', 'P2|Ok(Continue)'):
            result.append(line.replace('Ok(Continue)', 'Continue'))
            if line.startswith('P2|'):
                result.append('NO_INTERVENTION')
        else:
            raise ValueError(f'unknown or unsuccessful observation: {line!r}')
    assert sum(x.startswith('TX|') for x in result) == 2
    for marker in ('P1|Continue', 'P2|Continue', 'NO_INTERVENTION', 'IDENTITY|OWNED'):
        assert result.count(marker) == 2, marker
    return result, metadata


def compare(native, rust, rejected=False):
    if rejected:
        return (native.startswith('LOAD|ERR|') and rust.startswith('LOAD|ERR|')
                and 'TX|' not in native and 'TX|' not in rust)
    try:
        return observations(native, True) == observations(rust, False)
    except (ValueError, AssertionError, IndexError):
        return False


def main(root):
    expected = {p.stem for p in (Path(__file__).parent / 'inputs').glob('*.conf')}
    assert {p.name.removesuffix('.native.out') for p in root.glob('*.native.out')} == expected
    failed = []
    for name in sorted(expected):
        n = (root / f'{name}.native.out').read_text()
        r = (root / f'{name}.rust.out').read_text()
        if not compare(n, r, name == 'invalid'):
            failed.append(name)
        if name == 'reduced':
            assert not compare(n, r.replace('|3332|3332|3332|3', '|bad|bad|bad|3'))
            assert not compare(n, r + 'UNKNOWN|x\n')
            assert not compare(n, r.replace('P2|Ok(Continue)', 'P2|Err(error)'))
            assert not compare(n, r.replace('TX|0|', 'TX|9|'))
            assert not compare(n, r.replace('CALL|286301|round|2|2|2|1\n', ''))
    assert compare('LOAD|ERR|native', 'LOAD|ERR|rust', True)
    assert not compare('LOAD|ERR|native', 'LOAD|OK\n', True)
    print(f'{len(expected)} pairs; {2 * (len(expected)-1)} transactions; 1 rejection pair; differences: {failed}')
    return bool(failed)


if __name__ == '__main__':
    sys.exit(main(Path(sys.argv[1])))
