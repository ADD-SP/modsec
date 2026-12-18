import copy
import json
from pathlib import Path
import unittest

import reproduce


class ProbeControls(unittest.TestCase):
    def result(self):
        entry = dict(raw=dict(returncode=0), actual=dict(http_code=200, messages=['read']),
                     execution_evidence=dict(termination='all_phases_observed'))
        return dict(sides=dict(native=entry, rust=copy.deepcopy(entry)))

    def test_known_equal_and_different_values(self):
        result = self.result()
        self.assertEqual(reproduce.classify(result), 'match')
        result['sides']['rust']['actual']['messages'] = ['wrong']
        self.assertEqual(reproduce.classify(result), 'difference')

    def test_status_difference(self):
        result = self.result()
        result['sides']['rust']['actual']['http_code'] = 418
        self.assertEqual(reproduce.classify(result), 'difference')

    def test_process_phase_and_missing_projection_faults(self):
        for side in ('native', 'rust'):
            for key, value in [('raw', dict(returncode=1)),
                               ('execution_evidence', dict(termination='typed_engine_error_observed')),
                               ('actual', dict(http_code=200)), ('actual', dict(messages=[]))]:
                with self.subTest(side=side, key=key, value=value):
                    result = self.result()
                    result['sides'][side][key] = value
                    self.assertEqual(reproduce.classify(result), 'fault')
        self.assertEqual(reproduce.classify({}), 'fault')
        self.assertEqual(reproduce.classify(dict(fault='adapter')), 'fault')

    def test_fixed_local_inputs(self):
        cases = reproduce.cases(Path(__file__).with_name('inputs.json'))
        self.assertEqual(len(cases), 10)
        self.assertEqual(len({case['title'] for case in cases}), 10)
        for case in cases:
            self.assertEqual(case['request']['uri'], '/fruit')
            self.assertEqual(case['request']['method'], 'POST')
            self.assertEqual(case['expected'], dict(http_code=200))



if __name__ == '__main__':
    unittest.main()
