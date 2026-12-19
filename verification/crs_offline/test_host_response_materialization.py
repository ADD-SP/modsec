import unittest

from host_response_materialization import materialize_response


class DefaultResponseMaterializationTests(unittest.TestCase):
    def test_albedo_default_application_response_is_empty_200(self):
        result = materialize_response({"method": "GET", "uri": "/anything"})
        self.assertEqual((result.status, result.body, result.headers), (200, b"", ()))
        self.assertIn("server.handleDefault", result.source)
        # This is only the application response; don't mistake the known
        # upstream bytes for the HTTP response delivered to ModSecurity.
        self.assertIn("net_http_generated_headers_exact_values_and_order", result.unsupported)
        self.assertIn("nginx_proxy_generated_or_normalized_headers_exact_values_and_order",
                      result.unsupported)
        self.assertIn("wire_framing_connection_and_date_timing", result.unsupported)

    def test_explicit_fixture_preserves_exact_application_bytes_but_is_not_wire_complete(self):
        result = materialize_response({"response_status": 201,
                                       "response_headers": [["X-First", "a"],
                                                            ["X-Second", "b"]],
                                       "response_body": "hé"})
        self.assertEqual(result.status, 201)
        self.assertEqual(result.headers, (("X-First", "a"), ("X-Second", "b")))
        self.assertEqual(result.body, "hé".encode())
        self.assertEqual(result.source, "explicit-fixture")
        self.assertTrue(result.unsupported)

    def test_explicit_response_is_not_misrepresented_as_albedo_default(self):
        result = materialize_response({"response_status": 418, "response_body": "x",
                                       "response_headers": [["X-Test", "yes"]]})
        self.assertEqual((result.status, result.body, result.headers),
                         (418, b"x", (("X-Test", "yes"),)))
        self.assertEqual(result.source, "explicit-fixture")

    def test_malformed_response_fails_closed_without_fabricating_status(self):
        result = materialize_response({"response_status": "not a status"})
        self.assertIsNone(result.status)
        self.assertIsNone(result.body)
        self.assertIn("response_status_invalid", result.errors)

    def test_mismatch_remains_an_observation_for_assertion_not_rewritten(self):
        result = materialize_response({"response_status": 503, "response_body": "actual"})
        self.assertEqual(result.status, 503)
        self.assertEqual(result.body, b"actual")
        self.assertNotEqual(result.status, 200)

    def test_empty_or_irrelevant_stage_fields_do_not_invent_response_headers(self):
        result = materialize_response({"method": "POST", "uri": "/", "data": "x"})
        self.assertEqual(result.headers, ())
        self.assertEqual(result.body, b"")


if __name__ == "__main__":
    unittest.main()
