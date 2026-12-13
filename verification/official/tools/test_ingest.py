"""Focused checks for lossless transformations of official JSON cases."""
import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location('ingest', HERE / 'ingest.py')
ingest = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ingest)


class IngestTests(unittest.TestCase):
    def test_duplicate_header_keys_and_binary_body_survive(self):
        doc = json.loads(
            '{"request":{"headers":{"X":"one","X":"two"},'
            '"body":["a\\\\x00b"]},"expected":{"http_code":201}}',
            object_pairs_hook=ingest.pairs_object)
        line = ingest.case_line(b'rule', doc).split('\t')
        self.assertEqual(line[10], '2')
        self.assertEqual(line[11:15], ['58', '6f6e65', '58', '74776f'])
        self.assertEqual(line[15], r'a\x00b'.encode().hex())
        self.assertEqual(ingest.harness_bytes(r'a\\x00b'), b'a\x00b')

    def test_source_inventory_and_raw_component_input(self):
        fixture = (b'[{"type":"operator","name":"@streq","input":"\\\\xFF",'
                   b'"ret":1,"output":"ok"}]')
        doc = json.loads(fixture, object_pairs_hook=ingest.pairs_object)[0]
        self.assertEqual(ingest.harness_bytes(r'\\xFF'), b'\xff')
        self.assertEqual(ingest.harness_bytes(ingest.get(doc, 'output')), b'ok')
        self.assertEqual(ingest.get(doc, 'ret'), 1)

    def test_all_authoritative_paths_are_read_from_suite_manifest(self):
        paths = list(ingest.walk(Path('/opt/modsecurity-3.0.17')))
        self.assertGreater(len(paths), 5000)
        self.assertTrue(any('/regression/' in p.as_posix() for p, *_ in paths))
        self.assertTrue(any('/unit/' in p.as_posix() for p, *_ in paths))


if __name__ == '__main__':
    unittest.main()
