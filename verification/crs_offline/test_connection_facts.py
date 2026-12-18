"""KATs for local nginx/ModSecurity connection-fact attribution."""
from __future__ import annotations

import unittest

from connection_facts import connection_facts


class ConnectionFactsKAT(unittest.TestCase):
    def test_crs_955100_original_input_is_not_the_nginx_socket(self):
        # First request input in CRS 4.31.0's 955100.yaml; remaining request
        # fields are immaterial to connection facts.
        facts = connection_facts({
            "dest_addr": "127.0.0.1", "port": 80,
            "headers": {"Host": "localhost"}, "method": "POST",
            "version": "HTTP/1.1", "uri": "/reflect",
        }).as_mapping()
        self.assertEqual(facts["request_host"].value, "localhost")
        self.assertEqual(facts["request_host"].certainty, "fixture")
        self.assertIsNone(facts["server_port"].value)
        self.assertEqual(facts["server_port"].certainty, "unbound")
        self.assertEqual(facts["server_name"].certainty, "dynamic")
        self.assertEqual(facts["remote_addr"].value, None)

    def test_fixture_host_is_not_server_name_or_destination_port(self):
        facts = connection_facts(
            {"dest_addr": "localhost", "port": 80,
             "headers": {"Host": "example.test:9443"},
             "protocol": "https", "version": "HTTP/1.0"},
        ).as_mapping()
        self.assertEqual(facts["request_host"].value, "example.test:9443")
        self.assertEqual(facts["request_host"].certainty, "fixture")
        self.assertIsNone(facts["server_name"].value)
        self.assertEqual(facts["server_name"].certainty, "dynamic")
        self.assertEqual(facts["configured_server_name"].value, "localhost")
        self.assertIsNone(facts["server_port"].value)
        self.assertEqual(facts["server_port"].certainty, "unbound")
        self.assertEqual(facts["request_scheme"].value, "https")
        self.assertEqual(facts["request_protocol"].value, "HTTP/1.0")
        self.assertEqual(facts["remote_addr"].certainty, "unbound")
        self.assertIsNone(facts["remote_addr"].value)
        self.assertEqual(facts["server_addr"].certainty, "unbound")
        self.assertIsNone(facts["server_addr"].value)

    def test_absent_host_uses_configured_server_name_not_a_fabricated_header(self):
        facts = connection_facts({}).as_mapping()
        self.assertIsNone(facts["request_host"].value)
        self.assertEqual(facts["request_host"].certainty, "fixture")
        self.assertEqual(facts["server_name"].value, "localhost")
        self.assertEqual(facts["request_scheme"].value, "http")
        self.assertEqual(facts["request_scheme"].certainty, "default")

    def test_ordered_host_header_is_exact_and_duplicates_hold(self):
        facts = connection_facts({"ordered_headers": [
            ["X-Test", "ignored"], ["host", "first.test"]]}).as_mapping()
        self.assertEqual(facts["request_host"].value, "first.test")
        self.assertEqual(facts["request_host"].certainty, "fixture")
        self.assertIsNone(facts["server_name"].value)
        with self.assertRaisesRegex(ValueError, "multiple Host"):
            connection_facts({"ordered_headers": [
                ["Host", "a"], ["Host", "b"]]})

    def test_bad_config_and_fixture_types_fail_closed(self):
        for kwargs in ({"server_name": ""},):
            with self.subTest(kwargs=kwargs), self.assertRaises(ValueError):
                connection_facts({}, **kwargs)
        with self.assertRaises(ValueError):
            connection_facts({"ordered_headers": "Host: x"})


if __name__ == "__main__":
    unittest.main()
