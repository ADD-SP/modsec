import unittest

from host_request import map_request


class EffectiveRequestTests(unittest.TestCase):
    def test_pinned_defaults_and_presence_are_distinct(self):
        request = map_request({})
        self.assertEqual((request.method, request.uri, request.version), ("GET", "/", "HTTP/1.1"))
        self.assertEqual((request.protocol, request.dest_addr, request.port), ("http", "localhost", 80))
        self.assertEqual(request.headers, ())
        self.assertEqual(request.body, b"")
        self.assertEqual(request.present, frozenset())

    def test_explicit_fields_utf8_and_header_order_duplicates(self):
        request = map_request({"method": "POST", "uri": "/x", "version": "HTTP/2.0",
                               "ordered_headers": [["X-A", "1"], ["X-A", "2"]],
                               "data": "café", "port": 8080})
        self.assertEqual(request.headers, (("X-A", "1"), ("X-A", "2")))
        self.assertEqual(request.body, "café".encode())
        self.assertIn("data", request.present)
        self.assertNotIn("body", request.present)

    def test_invalid_shape_is_not_silently_normalized(self):
        for source in ({"port": True}, {"headers": {"X": 1}},
                       {"ordered_headers": [["X"]]}, {"method": None}):
            with self.subTest(source=source), self.assertRaises(ValueError):
                map_request(source)


if __name__ == "__main__":
    unittest.main()
