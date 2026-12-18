import copy
import unittest
import php_harness_receipts as p


class ReceiptTests(unittest.TestCase):
    def test_known_answer_and_fault_controls(self):
        raw = b'[{"name":"phpArgsNames","input":"abc"},{"name":"phpArgsNames","input":"a.b"}]'
        process = {'returncode': 1, 'stderr': '', 'stdout': ':test-result: PASS phpArgsNames abc\n:test-result: FAIL phpArgsNames a.b\n'}
        rows = p.harness_receipts(raw, process, 'fixture:2')
        self.assertEqual([r['original_assertion'] for r in rows], ['pass', 'fail'])
        self.assertEqual([r['ordinal'] for r in rows], [0, 1])
        for field, value in [('returncode', 0), ('stderr', 'diagnostic'),
                             ('stdout', process['stdout'].splitlines()[0]),
                             ('stdout', process['stdout'].replace('a.b', 'a.c')),
                             ('stdout', process['stdout'] + process['stdout'])]:
            bad = copy.deepcopy(process)
            bad[field] = value
            with self.assertRaises(ValueError):
                p.harness_receipts(raw, bad, 'fixture:2')

    def test_not_a_generic_unsafe_fixture_executor(self):
        for raw in (b'[{"name":"other","input":"abc"}]', b'[{"name":"phpArgsNames","input":"a\\nb"}]'):
            with self.assertRaises(ValueError):
                p.harness_receipts(raw, {'returncode': 0, 'stderr': '', 'stdout': 'anything\n'}, 'fixture')


if __name__ == '__main__':
    unittest.main()
