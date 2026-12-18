import unittest
from replay import equivalent


class ComparatorControls(unittest.TestCase):
    def test_known_answer_and_faults(self):
        good = b'LOAD\tOK\n' + b''.join(
            f'STAGE\t{i}\t{p}\t1\t0\t0\t200\n'.encode()
            for i in range(2) for p in range(1, 6))
        self.assertTrue(equivalent(good, good, {'native': 0, 'rust': 0}))
        for native, rust, exits in (
            (b'', b'', {'native': 0, 'rust': 0}),
            (good, good, {'native': 1, 'rust': 0}),
            (good, good.replace(b'200', b'403'), {'native': 0, 'rust': 0}),
            (good, good[:-1], {'native': 0, 'rust': 0}),
            (good.replace(b'STAGE\t0\t2', b'STAGE\t0\t1'),
             good.replace(b'STAGE\t0\t2', b'STAGE\t0\t1'),
             {'native': 0, 'rust': 0}),
            (b'LOAD\tERR\n', b'LOAD\tERR\n', {'native': 0, 'rust': 0}),
        ):
            self.assertFalse(equivalent(native, rust, exits))


if __name__ == '__main__':
    unittest.main()
