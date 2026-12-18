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

    def test_original_input_and_expectations_are_unchanged(self):
        path = Path('/opt/modsecurity-3.0.17/test/test-cases/regression/variable-RULE.json')
        original = json.loads(path.read_text())[6]
        generated = reproduce.cases(path)
        self.assertEqual(len(generated), 14)
        self.assertEqual(generated[-1], original)
        self.assertEqual(generated[-2]['rules'][:-1], original['rules'])
        self.assertEqual(generated[-2]['expected'], original['expected'])


if __name__ == '__main__':
    unittest.main()
