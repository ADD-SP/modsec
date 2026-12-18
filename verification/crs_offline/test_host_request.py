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

    def test_null_defaulted_scalars_use_defaults_but_retain_presence(self):
        fields = {"method": None, "uri": None, "version": None,
                  "protocol": None, "dest_addr": None, "port": None}
        request = map_request(fields)
        self.assertEqual((request.method, request.uri, request.version),
                         ("GET", "/", "HTTP/1.1"))
        self.assertEqual((request.protocol, request.dest_addr), ("http", "localhost"))
        self.assertEqual(request.port, 80)
        self.assertEqual(request.present, frozenset(fields))

    def test_port_zero_is_explicit_not_a_default(self):
        request = map_request({"port": 0})
        self.assertEqual(request.port, 0)
        self.assertEqual(request.present, frozenset({"port"}))

    def test_explicit_fields_utf8_and_header_order_duplicates(self):
        request = map_request({"method": "POST", "uri": "/x", "version": "HTTP/2.0",
                               "ordered_headers": [["X-A", "1"], ["X-A", "2"]],
                               "data": "café", "port": 8080})
        self.assertEqual(request.headers, (("X-A", "1"), ("X-A", "2")))
        self.assertEqual(request.body, "café".encode())
        self.assertIn("data", request.present)
        self.assertNotIn("body", request.present)

    def test_pinned_legacy_map_sort_and_nil_ordered_headers_fallback(self):
        # go-ftw 2.3.0 postProcessHeaders sorts legacy map keys; a nil Go
        # OrderedHeaders slice (including YAML null) takes that same path.
        for ordered in (None,):
            request = map_request({"headers": {"Z-last": "z", "A-first": "a"},
                                   "ordered_headers": ordered})
            self.assertEqual(request.headers, (("A-first", "a"), ("Z-last", "z")))
            self.assertIn("ordered_headers", request.present)
        self.assertEqual(map_request({"headers": {"Z": "z", "A": "a"}}).headers,
                         (("A", "a"), ("Z", "z")))

    def test_nonnull_empty_ordered_headers_stays_authoritative(self):
        request = map_request({"headers": {"X": "legacy"}, "ordered_headers": []})
        self.assertEqual(request.headers, ())

    def test_invalid_shape_is_not_silently_normalized(self):
        for source in ({"port": True}, {"port": "80"}, {"port": -1},
                       {"port": 65536}, {"headers": {"X": 1}},
                       {"ordered_headers": [["X"]]}, {"method": 7}):
            with self.subTest(source=source), self.assertRaises(ValueError):
                map_request(source)


if __name__ == "__main__":
    unittest.main()
