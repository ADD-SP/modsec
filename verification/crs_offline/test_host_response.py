import unittest

from host_response import plan_stage, plan_stages


class HostResponseTests(unittest.TestCase):
    def test_albedo_default_is_empty_success_not_an_intervention(self):
        plan = plan_stage({"method": "GET", "uri": "/"})
        self.assertEqual((plan.response.status, plan.response.headers, plan.response.body),
                         (200, (), b""))
        self.assertEqual(plan.response.source, "albedo-default")
        self.assertEqual(plan.phases, ("REQUEST_HEADERS", "RESPONSE_HEADERS",
                                       "RESPONSE_BODY", "LOGGING"))
        self.assertFalse(plan.faults)

    def test_body_callback_requires_nonempty_input_and_response_is_explicit(self):
        plan = plan_stage({"method": "POST", "uri": "/x", "data": "x",
                           "response_status": "201 Created",
                           "response_headers": [["Content-Type", "text/plain"], ["X", "y"]],
                           "response_body": "ok"})
        self.assertEqual(plan.phases, ("REQUEST_HEADERS", "REQUEST_BODY", "RESPONSE_HEADERS",
                                       "RESPONSE_BODY", "LOGGING"))
        self.assertEqual(plan.response.status, 201)
        self.assertEqual(plan.response.headers, (("Content-Type", "text/plain"), ("X", "y")))
        self.assertEqual(plan.response.body, b"ok")

    def test_explicit_response_without_body_still_dispatches_empty_body_phase(self):
        plan = plan_stage({"method": "GET", "response_status": 204})
        self.assertEqual(plan.phases, ("REQUEST_HEADERS", "RESPONSE_HEADERS",
                                       "RESPONSE_BODY", "LOGGING"))
        self.assertEqual(plan.response.body, b"")

    def test_empty_body_and_response_body_without_status_are_not_fabricated(self):
        plan = plan_stage({"method": "POST", "uri": "/", "data": "", "response_body": "body"})
        self.assertEqual(plan.phases, ("REQUEST_HEADERS", "LOGGING"))
        self.assertIn("response_status_missing_or_invalid", plan.faults)
        self.assertIsNone(plan.response)

    def test_ordered_stages_do_not_inherit_response(self):
        first, second = plan_stages([{"response_status": 202, "response_body": "one"}, {}])
        self.assertEqual(first.response.status, 202)
        self.assertEqual(second.response, plan_stage({}).response)

    def test_unknown_fields_and_invalid_status_are_explicit(self):
        plan = plan_stage({"response_status": 700, "oracle_magic": True})
        self.assertEqual(plan.unsupported, ("oracle_magic",))
        self.assertIn("response_status_out_of_range", plan.faults)
        self.assertIsNone(plan.response)

    def test_invalid_status_never_produces_usable_response_payload(self):
        for status in ("not-a-status", 99, 600):
            with self.subTest(status=status):
                plan = plan_stage({"response_status": status,
                                   "response_headers": [["X-Test", "value"]],
                                   "response_body": "body"})
                self.assertTrue(plan.faults)
                self.assertIsNone(plan.response)


if __name__ == "__main__":
    unittest.main()
