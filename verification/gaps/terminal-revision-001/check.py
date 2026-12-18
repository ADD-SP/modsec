"""Check every finite fixture against byte-exact known answers; fail closed."""
import re
import sys
from pathlib import Path


def check(native, rust):
    def rows(text):
        blocks = re.split(r'/tmp/rev-fixtures/(\d+)\.conf ', text)[1:]
        assert len(blocks) == 144, 'missing or extra fixture rows'
        result = dict(zip(blocks[::2], blocks[1::2]))
        assert set(result) == {f'{i:03}' for i in range(72)}, 'duplicate fixture rows'
        return result
    n, r = rows(native), rows(rust)
    for i in range(72):
        key = f'{i:03}'
        form = (i % 36) // 3
        ending = ['', '\n', '\r\n'][i % 3]
        rejected = form in [10, 11]
        assert ('loaded=-1' in n[key]) == rejected, ('native load', key)
        assert r[key].startswith('rejected:') == rejected, ('rust load', key)
        if rejected:
            continue
        expected = {
            0: 'berry-r9"' + ending, 1: 'berry-r9', 2: 'berry-r9',
            3: '', 4: ' berry-r9"' + ending, 5: 'berry-r9  "' + ending,
            6: 'pear\\"' + ending, 7: 'pear\\',
            8: '%{TX.fruit}"' + ending, 9: '"' + ending,
        }[form].encode().hex()
        for label, row in [('native', n[key]), ('rust', r[key])]:
            assert re.findall(r'^id=293901 rev=(.*)$', row, re.M) == [expected], (label, key, expected)
        assert 'headers=1\n' in n[key], ('native stage', key)
        assert 'headers=Ok(Continue)\n' in r[key], ('rust stage', key)


if __name__ == '__main__':
    native, rust = [Path(p).read_text() for p in sys.argv[1:]]
    check(native, rust)
    # Known-answer and fault controls execute on actual outputs, not mocks.
    for broken in [rust.replace('id=293901 rev=62657272792d723922', 'id=293901 rev=00', 1),
                   rust[:rust.rfind('/tmp/rev-fixtures/')]]:
        try:
            check(native, broken)
        except AssertionError:
            pass
        else:
            raise AssertionError('fault control was not detected')
    print('72/72 known-answer pairs pass (60 accepted, 12 rejected); both fault controls detected')
