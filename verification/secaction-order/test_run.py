import unittest
from run import native_headers


class NativeHeaderControls(unittest.TestCase):
    def test_stage_success_does_not_mean_no_intervention(self):
        raw = 'stage\trequest_headers\t1\t1\t403\t1\t\n' * 2
        self.assertEqual(native_headers(raw), [('1', '1', '403', '1', '')] * 2)

    def test_success_without_intervention_is_distinct(self):
        raw = 'stage\trequest_headers\t1\t0\t200\t0\t\n' * 2
        self.assertEqual(native_headers(raw), [('1', '0', '200', '0', '')] * 2)

    def test_missing_and_truncated_observations_reject(self):
        for raw in ['', 'stage\trequest_headers\t1\n' * 2, 'stage\trequest_headers\t1\t1\t403\t1\t\n']:
            with self.assertRaises(ValueError):
                native_headers(raw)


if __name__ == '__main__':
    unittest.main()
