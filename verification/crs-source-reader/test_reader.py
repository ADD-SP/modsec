"""Known-answer, type, presence, ordering and failure controls; no execution."""
import base64
import hashlib
import gzip
import json
import subprocess
import sys
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from reader import PREFIX, ingest, inventory, mapping


NORMAL = b'''rule_id: 42
tests:
  - test_id: "01"
    stages:
      - input:
          method: GET
          uri: /garden
          headers: {X-Fruit: pear, X-Empty: ""}
          data: "caf\\u00e9\\0"
        output: {status: 200}
      - input: {method: HEAD}
        output: null
      - input: {}
'''


class ReaderTests(unittest.TestCase):
    def test_known_answer_bytes_types_presence_sequence(self):
        record = ingest(NORMAL, 'garden.yaml')
        self.assertEqual(record['status'], 'ingested', record.get('reason'))
        self.assertEqual(base64.b64decode(record['raw_base64']), NORMAL)
        self.assertEqual(record['identity']['sha256'], hashlib.sha256(NORMAL).hexdigest())
        test = record['tests'][0]
        self.assertEqual(test['test_id']['value'], '01')
        self.assertEqual(test['test_id']['tag'], PREFIX + 'str')
        self.assertEqual(test['rule_id']['tag'], PREFIX + 'int')
        stages = test['stages']
        self.assertEqual([s['identity']['stage_ordinal'] for s in stages], [0, 1, 2])
        self.assertEqual([s['expectation_present'] for s in stages], [True, True, False])
        self.assertEqual(stages[1]['expectation']['tag'], PREFIX + 'null')
        self.assertNotIn('expectation', stages[2])
        fields = mapping(stages[0]['input'], 'input')
        self.assertEqual(fields['data']['value'], 'café\0')
        self.assertEqual([k['value'] for k, _ in fields['headers']['entries']], ['X-Fruit', 'X-Empty'])
        span = fields['data']['span']
        self.assertEqual(NORMAL[span['start_byte']:span['end_byte']], b'"caf\\u00e9\\0"')
        self.assertEqual(span['line'], 9)
        self.assertEqual(stages[2]['input']['entries'], [])
        self.assertTrue(all(s['execution'] == 'held' for s in stages))

    def test_scalar_tags_no_construction_or_coercion(self):
        raw = NORMAL.replace(b'method: GET', b'method: GET\n          flag: false\n          integer: 001\n          quoted: "001"\n          empty:\n          bytes: !!binary cGVhcg==')
        record = ingest(raw, 'types.yaml')
        self.assertEqual(record['status'], 'ingested', record['reason'])
        fields = mapping(record['tests'][0]['stages'][0]['input'], 'input')
        for key, tag, value in [('flag', 'bool', 'false'), ('integer', 'int', '001'),
                                ('quoted', 'str', '001'), ('empty', 'null', ''),
                                ('bytes', 'binary', 'cGVhcg==')]:
            self.assertEqual((fields[key]['tag'], fields[key]['value']), (PREFIX + tag, value))

    def test_utf8_and_crlf_span_is_byte_offset(self):
        raw = NORMAL.replace(b'/garden', '/café'.encode()).replace(b'\n', b'\r\n')
        record = ingest(raw, 'unicode.yaml')
        self.assertEqual(record['status'], 'ingested', record['reason'])
        fields = mapping(record['tests'][0]['stages'][0]['input'], 'input')
        for key, expected in [('uri', '/café'.encode()), ('data', b'"caf\\u00e9\\0"')]:
            span = fields[key]['span']
            self.assertEqual(raw[span['start_byte']:span['end_byte']], expected)

    def test_fail_closed_retains_exact_source(self):
        controls = [b'', b'\xff', b'{}', b'tests: [', b'---\n{}\n---\n{}',
                    NORMAL.replace(b'rule_id: 42', b'rule_id: 42\nrule_id: 43'),
                    NORMAL.replace(b'method: GET', b'method: !unknown GET'),
                    NORMAL.replace(b'method: GET', b'method: &method GET'),
                    NORMAL.replace(b'method: GET', b'method: *missing'),
                    NORMAL.replace(b'stages:', b'stages: {}\n    ignored:'),
                    NORMAL.replace(b'test_id: "01"', b'test_id: null'),
                    NORMAL.replace(b'input: {}', b'input: null'),
                    NORMAL.replace(b'input: {}', b'other: {}'),
                    b'%YAML 1.1\n---\n' + NORMAL,
                    b'x: ' + b'[' * 81 + b']' * 81,
                    NORMAL + b'  - test_id: "01"\n    stages: []\n']
        for raw in controls:
            with self.subTest(raw=raw[:70]):
                record = ingest(raw, 'held.yaml')
                self.assertEqual(record['status'], 'held')
                self.assertTrue(record['reason'])
                self.assertEqual(record['tests'], [])
                self.assertEqual(base64.b64decode(record['raw_base64']), raw)
                self.assertEqual(record['execution'], 'held')

    def test_empty_sequence_and_identity_not_id_only(self):
        a = ingest(b'rule_id: 42\ntests: []\n', 'a.yaml')
        self.assertEqual(a['status'], 'ingested')
        self.assertEqual(a['tests'], [])
        a, b = (ingest(NORMAL, path) for path in ['a.yaml', 'b.yaml'])
        self.assertNotEqual(a['tests'][0]['identity'], b['tests'][0]['identity'])

    def test_inventory_does_not_omit_held_sources(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'normal.yaml').write_bytes(NORMAL)
            (root / 'bad.yml').write_bytes(b'tests: [')
            (root / 'link.yaml').symlink_to(root / 'normal.yaml')
            result = inventory(root)
            self.assertEqual(result['file_count'], 3)
            self.assertEqual(result['test_count'], 1)
            self.assertEqual(result['stage_count'], 3)
            self.assertEqual(result['executed_count'], 0)
            self.assertEqual([r['status'] for r in result['files']], ['held', 'held', 'ingested'])

    def test_dependency_and_size_guards(self):
        for target, value in [('reader.__version__', '0.0.0'),
                              ('reader.sys.version_info', (3, 12)),
                              ('reader.MAX_BYTES', len(NORMAL) - 1),
                              ('reader.MAX_NODES', 3)]:
            with self.subTest(target=target), patch(target, value):
                result = ingest(NORMAL, 'garden.yaml')
                self.assertEqual(result['status'], 'held')
                self.assertEqual(base64.b64decode(result['raw_base64']), NORMAL)
        with patch('reader.MAX_BYTES', len(NORMAL)):
            self.assertEqual(ingest(NORMAL, 'garden.yaml')['status'], 'ingested')

    def test_reproduction_cli_archive_known_answer(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / 'sources'
            root.mkdir()
            (root / 'garden.yaml').write_bytes(NORMAL)
            output = Path(directory) / 'evidence'
            run = subprocess.run([sys.executable, str(Path(__file__).with_name('check.py')),
                                  str(root), str(output)], capture_output=True, text=True)
            self.assertEqual(run.returncode, 0, run.stderr)
            summary = json.loads((output / 'summary.json').read_text())
            self.assertEqual(summary['counts'], {'files': 1, 'ingested': 1, 'tests': 1, 'stages': 3})
            self.assertEqual(summary['executed'], 0)
            self.assertEqual(summary['compatibility'], 'held')
            with gzip.open(output / 'records.jsonl.gz', 'rt') as stream:
                records = [json.loads(line) for line in stream]
            self.assertEqual(len(records), 1)
            self.assertEqual(base64.b64decode(records[0]['raw_base64']), NORMAL)
            self.assertEqual(summary['sources'], [records[0]['identity']])

    def test_original_benign_crs_record(self):
        path = Path('/opt/owasp-crs-4.31.0/tests/regression/tests/REQUEST-911-METHOD-ENFORCEMENT/911100.yaml')
        if not path.is_file():
            self.skipTest('original CRS offline image unavailable; source check held')
        raw = path.read_bytes()
        result = ingest(raw, path.name)
        self.assertEqual(result['status'], 'ingested', result['reason'])
        first = result['tests'][0]
        self.assertEqual(first['test_id']['value'], '1')
        fields = mapping(first['stages'][0]['input'], 'input')
        self.assertEqual(fields['method']['value'], 'GET')
        self.assertEqual(fields['uri']['value'], '/get')
        self.assertEqual(fields['version']['value'], 'HTTP/1.1')
        self.assertEqual(fields['port']['value'], '80')
        expectation = mapping(first['stages'][0]['expectation'], 'output')
        ids = mapping(expectation['log'], 'log')['no_expect_ids']['items']
        self.assertEqual([n['value'] for n in ids], ['911100'])
        span = fields['method']['span']
        self.assertEqual(raw[span['start_byte']:span['end_byte']], b'"GET"')
        self.assertEqual(span['line'], 11)


if __name__ == '__main__':
    unittest.main()
