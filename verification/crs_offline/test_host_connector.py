import unittest

from host_connector import process_intervention


class ConnectorInterventionTests(unittest.TestCase):
    def test_absent_and_status_200_are_pass_through(self):
        self.assertEqual(process_intervention(None).action, "pass")
        self.assertEqual(process_intervention({"status": 200}).action, "pass")

    def test_non_200_status_returns_connector_response(self):
        result = process_intervention({"status": 403})
        self.assertEqual((result.action, result.status), ("respond", 403))

    def test_redirect_sets_location_and_blocks_after_headers(self):
        result = process_intervention({"url": "/local", "status": 302})
        self.assertEqual((result.action, result.status, result.location),
                         ("redirect", 302, "/local"))
        self.assertEqual(process_intervention({"url": "/local"}, headers_sent=True).fault,
                         "headers_already_sent")

    def test_invalid_values_and_missing_context_are_explicit_faults(self):
        self.assertEqual(process_intervention({"status": True}).fault,
                         "invalid_intervention_status")
        self.assertEqual(process_intervention({"url": ""}).fault,
                         "invalid_intervention_url")
        self.assertEqual(process_intervention({}, context_available=False).fault,
                         "transaction_context_unavailable")


if __name__ == "__main__":
    unittest.main()
