"""Parser-independent regression controls for empty go-ftw ID assertions."""
import unittest

from original_predicates import evaluate, verdict

PREFIX = 'tag:yaml.org,2002:'


def scalar(value, tag):
    return {'kind': 'scalar', 'tag': PREFIX + tag, 'value': str(value)}


def mapping(entries):
    return {'kind': 'mapping', 'tag': PREFIX + 'map', 'entries': [
        (scalar(key, 'str'), value) for key, value in entries
    ]}


def expectation(**predicates):
    logs = mapping([(key, {'kind': 'sequence', 'tag': PREFIX + 'seq',
                            'items': [scalar(item, 'int') for item in values]})
                    for key, values in predicates.items()])
    return mapping([('log', logs)])


class EmptyIdPredicateTests(unittest.TestCase):
    def test_empty_plural_assertions_are_noops_with_any_log_observation(self):
        expected = expectation(expect_ids=[], no_expect_ids=[])
        for observed in (None, [], [42]):
            with self.subTest(observed=observed):
                result = evaluate(True, expected, log_ids=observed)
                self.assertEqual([item['result'] for item in result], ['pass', 'pass'])
                self.assertEqual(verdict(result), 'pass')

    def test_nonempty_controls_still_require_and_check_observed_ids(self):
        expected = mapping([('log', mapping([('expect_id', scalar(41, 'int'))]))])
        self.assertEqual(verdict(evaluate(True, expected, log_ids=[41])), 'pass')
        self.assertEqual(verdict(evaluate(True, expected, log_ids=[])), 'fail')
        self.assertEqual(verdict(evaluate(True, expected)), 'held')

    def test_nonempty_plural_expectations_use_pinned_all_none_semantics(self):
        expected = expectation(expect_ids=[41, 42])
        self.assertEqual(evaluate(True, expected, log_ids=[41, 42])[0]['result'], 'pass')
        self.assertEqual(evaluate(True, expected, log_ids=[41])[0]['result'], 'fail')
        forbidden = expectation(no_expect_ids=[41, 42])
        self.assertEqual(evaluate(True, forbidden, log_ids=[])[0]['result'], 'pass')
        self.assertEqual(evaluate(True, forbidden, log_ids=[42])[0]['result'], 'fail')


if __name__ == '__main__':
    unittest.main()
