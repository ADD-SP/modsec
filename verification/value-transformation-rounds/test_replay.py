import unittest
from replay import equivalent


class ComparatorControls(unittest.TestCase):
    def test_known_answer_and_faults(self):
        good = b'LOAD\tOK\n' + b'STAGE\t0\t1\t1\t0\t0\t200\n' * 10
        self.assertTrue(equivalent(good, good, {'native': 0, 'rust': 0}))
        for native, rust, exits in (
            (b'', b'', {'native': 0, 'rust': 0}),
            (good, good, {'native': 1, 'rust': 0}),
            (good, good.replace(b'200', b'403'), {'native': 0, 'rust': 0}),
            (good, good[:-1], {'native': 0, 'rust': 0}),
            (b'LOAD\tERR\n', b'LOAD\tERR\n', {'native': 0, 'rust': 0}),
        ):
            self.assertFalse(equivalent(native, rust, exits))


if __name__ == '__main__':
    unittest.main()
