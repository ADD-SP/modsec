import unittest

from host_response_materialization import materialize_default_response


class DefaultResponseMaterializationTests(unittest.TestCase):
    def test_albedo_default_application_response_is_empty_200(self):
        result = materialize_default_response({"method": "GET", "uri": "/anything"})
        self.assertEqual((result.status, result.body, result.headers), (200, b"", ()))
        self.assertIn("server.handleDefault", result.source)
        self.assertIn("net_http_generated_headers_exact_values_and_order", result.unsupported)
        self.assertIn("wire_framing_connection_and_date_timing", result.unsupported)

    def test_explicit_response_is_not_misrepresented_as_albedo_default(self):
        result = materialize_default_response({"response_status": 418, "response_body": "x"})
        self.assertEqual((result.status, result.body, result.headers), (200, b"", ()))
        self.assertEqual(result.source, "not-materialized")
        self.assertEqual(result.unsupported, ("fixture_response_override_not_default",))

    def test_empty_or_irrelevant_stage_fields_do_not_invent_response_headers(self):
        result = materialize_default_response({"method": "POST", "uri": "/", "data": "x"})
        self.assertEqual(result.headers, ())
        self.assertEqual(result.body, b"")


if __name__ == "__main__":
    unittest.main()
