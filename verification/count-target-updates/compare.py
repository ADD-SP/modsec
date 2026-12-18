"""Bounded inert author comparison; not a formal-random verification tool."""
import importlib.util
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location(
    'count_observations', ROOT.parent / 'regex-count-admission/compare.py')
observations = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observations)


def main(output):
    failures = []
    for directory, sources, uris, expected_files in [
        ('original', ROOT.parent / 'appended-args-semantics/inputs',
         ROOT / 'uris.txt', 48),
        ('variants', output / 'variant-inputs', ROOT / 'variant-uris.txt', 252),
    ]:
        expected = {f'{source.stem}.{mode}.native.out'
                    for source in sources.glob('*.conf')
                    for mode in ('query', 'form')}
        actual = {p.name for p in (output / directory).glob('*.native.out')}
        assert len(expected) == expected_files
        assert expected == actual, (directory, expected - actual, actual - expected)
        count = len(uris.read_text().splitlines())
        for name in sorted(expected):
            native = (output / directory / name).read_text()
            rust = (output / directory / name.replace('.native.', '.rust.')).read_text()
            if not observations.compare(native, rust, count):
                failures.append(f'{directory}/{name}')
    print('48 original pairs / 624 transactions; 252 variant pairs / '
          '4536 transactions; differences:', failures)
    return bool(failures)


if __name__ == '__main__':
    # Known-answer negative controls preserve the reused comparator's scope.
    n = ('LOAD|OK\nTX|0|/\nP1RET|1\nP2RET|1\n'
         'INTERVENTION|0|0|0\nKEEP|1|2|fruit|0\n')
    r = 'LOAD|OK\nTX|0|/\nP1|Ok(Continue)\nP2|Ok(Continue)\nKEEP|1|2|fruit|0\n'
    assert observations.compare(n, r, 1)
    assert not observations.compare(n, r.replace('|fruit|0', '|fruit|1'), 1)
    assert not observations.compare(n, r.replace('P2|Ok', 'P2|Err'), 1)
    assert not observations.compare(n, r.replace('TX|0|/', 'TX|1|/'), 1)
    sys.exit(main(Path(sys.argv[1])))
