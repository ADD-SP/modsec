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
                       {"port": 65536}, {"headers": {"X": []}},
                       {"ordered_headers": [["X"]]}, {"method": 7}):
            with self.subTest(source=source), self.assertRaises(ValueError):
                map_request(source)

    def test_yaml_header_scalars_match_ftw_string_schema(self):
        from yaml_subset import loads
        request = map_request(loads("headers: {Content-Length: 0, X-Name: plain, X-Quoted: 'true'}"))
        self.assertEqual(request.headers, (("Content-Length", "0"),
                                            ("X-Name", "plain"), ("X-Quoted", "true")))
        for value in (None, [], {}, ("x",), 1.5):
            with self.subTest(value=value), self.assertRaisesRegex(ValueError, "exact supported"):
                map_request({"headers": {"X": value}})

    def test_integer_header_uses_retained_yaml_lexeme_and_unknown_int_fails_closed(self):
        from yaml_subset import loads, YamlInteger

        for spelling in ("0", "7", "-7", "+7"):
            with self.subTest(spelling=spelling):
                parsed = loads("headers: {X: " + spelling + "}")
                value = parsed["headers"]["X"]
                self.assertIsInstance(value, YamlInteger)
                self.assertEqual(map_request(parsed).headers, (("X", spelling),))
        for spelling in ("00", "01", "0x10", "1_000", "null", "~", "true", "false"):
            with self.subTest(spelling=spelling):
                parsed = loads("headers: {X: " + spelling + "}")
                # Unsupported/non-decimal spellings are plain text (or null)
                # under this bounded YAML subset; no numeric normalization.
                value = parsed["headers"]["X"]
                if isinstance(value, str):
                    if spelling in ("null", "~", "true", "false", "00", "01", "0x10", "1_000"):
                        with self.assertRaises(ValueError):
                            map_request(parsed)
                        continue
                    self.assertEqual(map_request(parsed).headers, (("X", spelling),))
                else:
                    with self.assertRaises(ValueError):
                        map_request(parsed)

    def test_quoted_ambiguous_scalars_are_literal_text(self):
        from yaml_subset import loads
        for spelling in ("00", "01", "0x10", "1_000", "1e3", ".5", "true", "false",
                         "null", "~", "yes", "no", "on", "off", "2024-01-02"):
            parsed = loads("headers: {X: '" + spelling + "'}")
            self.assertEqual(map_request(parsed).headers, (("X", spelling),))
        with self.assertRaisesRegex(ValueError, "exact supported"):
            map_request({"headers": {"X": int("7")}})

    def test_unquoted_schema_ambiguous_forms_are_held_but_plain_text_is_kept(self):
        from yaml_subset import loads
        ambiguous = ("yes", "no", "on", "off", "1e3", ".5", "0b101", ".nan",
                     "2024-01-02", "2024-01-02T12:30:00Z")
        for spelling in ambiguous:
            with self.subTest(spelling=spelling):
                parsed = loads("headers: {X: " + spelling + "}")
                with self.assertRaises(ValueError):
                    map_request(parsed)
        for spelling in ("plain", "application/json", "0abc", "x-123"):
            with self.subTest(spelling=spelling):
                parsed = loads("headers: {X: " + spelling + "}")
                self.assertEqual(map_request(parsed).headers, (("X", spelling),))

    def test_ftw_generated_headers_are_separate_and_source_attributed(self):
        post = map_request({"method": "POST"})
        self.assertEqual(post.headers, ())
        self.assertEqual(post.wire_headers, (("Connection", "close"), ("Content-Length", "0")))
        self.assertEqual(post.header_sources, ("go-ftw:AddStandardHeaders",) * 2)
        body = map_request({"method": "POST", "data": "café"})
        self.assertEqual(body.wire_headers, (("Content-Type", "application/x-www-form-urlencoded"),
                                        ("Connection", "close"), ("Content-Length", "5")))
        self.assertEqual(body.header_sources[0], "go-ftw:BuildRequest")

    def test_ftw_body_method_regex_matches_pinned_alternation_anchors(self):
        # go-ftw 2.3.0 uses `^POST|PUT|PATCH|DELETE$`, not a grouped regex.
        # Preserve the actual matching behavior rather than broadening/correcting it.
        for method in ("POST", "PUT", "PATCH", "DELETE", "XPUT", "XPATCH", "XDELETE"):
            with self.subTest(method=method):
                request = map_request({"method": method})
                self.assertIn(("Content-Length", "0"), request.wire_headers)
        for method in ("GET", "XPOST", "XGETX", "XOPTIONSX", "DELETEZ"):
            with self.subTest(method=method):
                request = map_request({"method": method})
                self.assertNotIn(("Content-Length", "0"), request.wire_headers)

    def test_ftw_autocomplete_opt_out_and_explicit_fields_are_not_overwritten(self):
        disabled = map_request({"method": "POST", "autocomplete_headers": False})
        self.assertEqual(disabled.wire_headers, ())
        stopped = map_request({"method": "POST", "stop_magic": True})
        self.assertEqual(stopped.wire_headers, ())
        explicit = map_request({"method": "POST", "ordered_headers": [
            ["connection", "keep-alive"], ["Content-Length", "9"]]})
        self.assertEqual(explicit.headers, (("connection", "keep-alive"), ("Content-Length", "9")))
        self.assertEqual(explicit.wire_headers, explicit.headers)
        self.assertEqual(explicit.header_sources, ("fixture", "fixture"))
        with self.assertRaisesRegex(ValueError, "autocomplete_headers"):
            map_request({"autocomplete_headers": "yes"})


if __name__ == "__main__":
    unittest.main()
