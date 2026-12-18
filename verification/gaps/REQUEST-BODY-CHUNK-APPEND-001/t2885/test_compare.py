import pathlib
import unittest
from compare import compare

HERE = pathlib.Path(__file__).parent

class Controls(unittest.TestCase):
    def setUp(self):
        self.n = (HERE / 'reject.native.raw.txt').read_text()
        self.r = (HERE / 'reject.rust.raw.txt').read_text()

    def test_actual_pair(self):
        compare(self.n, self.r)

    def test_append_return_fault(self):
        with self.assertRaises(AssertionError):
            compare(self.n, self.r.replace('APPEND\twhole\t1', 'APPEND\twhole\t0', 1))

    def test_readback_fault(self):
        with self.assertRaises(AssertionError):
            compare(self.n, self.r.replace('BODY\twhole\tbanana', 'BODY\twhole\tpear', 1))

    def test_flag_fault(self):
        with self.assertRaises(AssertionError):
            compare(self.n, self.r.replace('inbound=<0>', 'inbound=<1>', 1))

    def test_missing_phase(self):
        with self.assertRaises(AssertionError):
            compare(self.n, self.r.replace('PHASE\twhole\tphase2\t1\n', '', 1))

    def test_missing_fixture(self):
        with self.assertRaises(AssertionError):
            compare(self.n, '\n'.join(x for x in self.r.splitlines() if '\tfresh-whole\t' not in x))

    def test_missing_host_readback(self):
        with self.assertRaises(AssertionError):
            compare(self.n, self.r.replace('BODY\twhole\tbanana\n', '', 1))

    def test_retained_length_fault(self):
        with self.assertRaises(AssertionError):
            compare(self.n, self.r.replace('APPEND\twhole\t1\t6', 'APPEND\twhole\t1\t5', 1))

    def test_intervention_fault(self):
        with self.assertRaises(AssertionError):
            compare(self.n, self.r.replace('\t1\t403', '\t0\t200', 1))

    def test_duplicate_phase(self):
        with self.assertRaises(AssertionError):
            compare(self.n, self.r + 'PHASE\twhole\tphase2\t1\n')

if __name__ == '__main__':
    unittest.main()
