"""Known-output and deliberate-mismatch checks for the bounded author comparator."""
import unittest
from pathlib import Path

from compare import compare


class ComparisonTests(unittest.TestCase):
    def setUp(self):
        root = Path(__file__).parent / 'after'
        self.native = (root / 'ordinary.native.out').read_text()
        self.rust = (root / 'ordinary.rust.out').read_text()

    def test_actual_client_output(self):
        self.assertTrue(compare(self.native, self.rust, 3))

    def test_each_emitted_observation_is_checked(self):
        for field in ('TX', 'CALL', 'KEEP', 'META', 'TXREAD', 'IDENTITY', 'P1', 'P2'):
            with self.subTest(field=field):
                rows = self.rust.splitlines()
                index = next(i for i, row in enumerate(rows) if row.startswith(field + '|'))
                rows[index] += '|changed'
                self.assertFalse(compare(self.native, '\n'.join(rows), 3))
                del rows[index]
                self.assertFalse(compare(self.native, '\n'.join(rows), 3))

    def test_unknown_rows_fail_closed(self):
        # The clients currently emit no COUNT rows. Future fields must not be
        # silently omitted by a prefix allowlist (the prior review concern).
        self.assertFalse(compare(self.native + 'COUNT|7\n', self.rust, 3))
        self.assertFalse(compare(self.native, self.rust + 'COUNT|7\n', 3))

    def test_phase_intervention_and_association(self):
        self.assertFalse(compare(self.native.replace('INTERVENTION|0|0|0',
                                                   'INTERVENTION|1|403|1'), self.rust, 3))
        self.assertFalse(compare(self.native.replace('P2RET|1', 'P2RET|0'), self.rust, 3))
        self.assertFalse(compare(self.native, self.rust.replace('TX|1|', 'TX|8|'), 3))

    def test_rejections_are_corresponding_and_do_not_execute(self):
        root = Path(__file__).parent / 'after'
        for case in ('invalid-regex', 'invalid-empty'):
            n = (root / f'{case}.native.out').read_text()
            r = (root / f'{case}.rust.out').read_text()
            self.assertTrue(compare(n, r, 0, True))
            self.assertFalse(compare(n, 'LOAD|ERR|unrelated rejection', 0, True))
            self.assertFalse(compare(n, r + '\nTX|0|/\n', 0, True))
        self.assertFalse(compare((root / 'invalid-regex.native.out').read_text(),
                                 (root / 'invalid-empty.rust.out').read_text(), 0, True))


if __name__ == '__main__':
    unittest.main()
