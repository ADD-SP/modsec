import unittest
from random_verify import Case, generate, normalize, reduce_case

class ToolTests(unittest.TestCase):
    def test_determinism_and_coverage(self):
        a=list(generate(41,80)); b=list(generate(41,80))
        self.assertEqual([x.canonical() for x in a],[x.canonical() for x in b])
        self.assertGreater(len({x.key() for x in a}),70)
        self.assertGreater(len({f for x in a for f in x.features}),10)
        self.assertTrue(any(x.mutation != "none" for x in a))
    def test_id_mapping_order_and_volatile(self):
        a=normalize({"events":[{"id":"a","timestamp":"1"},{"id":"b","timestamp":"2"}]})
        b=normalize({"events":[{"id":"x","timestamp":"3"},{"id":"y","timestamp":"4"}]})
        self.assertEqual(a,b)
        self.assertNotEqual(a,normalize({"events":[{"id":"a","timestamp":"1"},{"id":"a","timestamp":"2"}]}))
    def test_reducer_preserves_mismatch_predicate(self):
        c=Case("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1,phase:1,pass\"", "", {}, [], ())
        reduced=reduce_case(c,lambda trial: "difference" if "SecRule" in trial.rules else "same","difference")
        self.assertIn("SecRule",reduced.rules)
        self.assertEqual("difference", "difference" if "SecRule" in reduced.rules else "same")

if __name__=='__main__': unittest.main()
