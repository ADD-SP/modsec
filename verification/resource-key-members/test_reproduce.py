import copy
import unittest
import reproduce


class VerdictControls(unittest.TestCase):
    def setUp(self):
        entry = dict(raw=dict(returncode=0), actual=dict(kind='execution', http_code=418),
                     execution_evidence=dict(termination='all_phases_observed'))
        self.result = dict(sides={side: copy.deepcopy(entry) for side in ('native', 'rust')})

    def test_known_answer(self):
        self.assertTrue(reproduce.confirmed(self.result))
        self.result['sides']['rust']['actual']['kind'] = 'rejection'
        self.assertTrue(reproduce.confirmed(self.result))

    def test_wrong_status_is_not_confirmed(self):
        self.result['sides']['rust']['actual']['http_code'] = 200
        self.assertFalse(reproduce.confirmed(self.result))

    def test_missing_side_is_not_confirmed(self):
        del self.result['sides']['native']
        self.assertFalse(reproduce.confirmed(self.result))

    def test_phase_error_or_load_error_is_not_confirmed(self):
        for kind in ('stage_error', 'load_rejection'):
            with self.subTest(kind=kind):
                self.result['sides']['native']['actual']['kind'] = kind
                self.assertFalse(reproduce.confirmed(self.result))

    def test_incomplete_or_failed_process_is_not_confirmed(self):
        for side in ('native', 'rust'):
            bad = copy.deepcopy(self.result)
            bad['sides'][side]['execution_evidence']['termination'] = 'typed_engine_error_observed'
            self.assertFalse(reproduce.confirmed(bad))
            bad = copy.deepcopy(self.result)
            bad['sides'][side]['raw']['returncode'] = 1
            self.assertFalse(reproduce.confirmed(bad))

    def test_hold_or_harness_fault_is_not_confirmed(self):
        for key, value in [('held_reasons', ['missing_evidence']), ('fault', 'harness_fault')]:
            bad = copy.deepcopy(self.result)
            bad[key] = value
            self.assertFalse(reproduce.confirmed(bad))

    def test_case_inventory_is_bounded_and_synthetic(self):
        cases = list(reproduce.cases())
        self.assertEqual(len(cases), 8)
        self.assertEqual(len({case['title'] for case in cases}), 8)
        self.assertTrue(all(case['expected'] == dict(http_code=418) for case in cases))


if __name__ == '__main__':
    unittest.main()
