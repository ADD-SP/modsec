"""Known-answer/fault controls for the conservative local host (no sockets)."""
import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from explicit_execution import encode
from local_profile import PROFILE, link, materialize, prepare
from reader import Held, ingest

SIMPLE = b'''rule_id: 42
tests:
  - test_id: 1
    stages:
      - input: {method: GET, uri: /get, headers: {Host: localhost}}
        output: {log: {no_expect_ids: [42]}}
'''


class LocalProfileTests(unittest.TestCase):
    def test_absence_and_exact_source_override(self):
        original = ingest(SIMPLE, 'ordinary.yaml')
        before = copy.deepcopy(original)
        report, records = prepare(original, encode)
        self.assertEqual(original, before)
        self.assertEqual(len(records), 1)
        values = copy.deepcopy(PROFILE)
        values.update(uri=b'/get'.hex(), headers=[[b'Host'.hex(), b'localhost'.hex()]])
        self.assertEqual(records[0]['input'], values)
        self.assertEqual(records[0]['expectations']['original'], original['tests'][0]['stages'][0]['expectation'])
        self.assertEqual(report['original'], original)
        self.assertEqual(report['compatibility'], 'held')
        self.assertEqual(report['tests'][0]['stages'][0]['expectations'], 'held')
        self.assertIn(b'local ordinary response\n', encode(records[0]))

    def test_present_empty_and_missing_headers_are_distinct(self):
        for text, headers in [(b'{}', []), (b'{headers: {}}', []),
                              (b'{headers: {Host: localhost}}', [[b'Host'.hex(), b'localhost'.hex()]])]:
            raw = SIMPLE.replace(b'{method: GET, uri: /get, headers: {Host: localhost}}', text)
            record = ingest(raw, 'ordinary.yaml')
            mapped = materialize(record['tests'][0]['stages'][0])
            self.assertEqual(mapped['input']['headers'], headers)
        raw = SIMPLE.replace(b'{method: GET, uri: /get, headers: {Host: localhost}}', b'{data: ""}')
        self.assertEqual(prepare(ingest(raw, 'empty.yaml'), encode)[1][0]['input']['body'], '')

    def test_unknown_controls_values_types_fail_closed(self):
        for replacement in [b'{method: UNKNOWN}', b'{uri: /unreviewed}',
                            b'{data: unreviewed}', b'{data: 1}', b'{data: null}',
                            b'{headers: {Host: example.invalid}}', b'{headers: {Unknown: ordinary}}',
                            b'{pre_request: never_execute}', b'{data: !!binary YQ==}']:
            original = ingest(SIMPLE.replace(b'{method: GET, uri: /get, headers: {Host: localhost}}', replacement), 'held.yaml')
            report, records = prepare(original, encode)
            self.assertEqual(records, [], replacement)
            self.assertEqual(report['original'], original)
            self.assertEqual(report['tests'][0]['stages'][0]['local_dispatch'], 'held')
        for raw in [b'pre_request: inert\n' + SIMPLE,
                    SIMPLE.replace(b'    stages:', b'    enabled: false\n    stages:'),
                    SIMPLE.replace(b'      - input:', b'      - sleep: 1\n        input:')]:
            self.assertEqual(prepare(ingest(raw, 'control.yaml'), encode)[1], [])

    def test_whole_test_atomicity_order_and_expectation_independence(self):
        raw = SIMPLE + b'      - input: {method: HEAD}\n'
        original = ingest(raw, 'two.yaml')
        report, records = prepare(original, encode)
        self.assertEqual([r['identity']['stage_ordinal'] for r in records], [0, 1])
        changed = raw.replace(b'no_expect_ids: [42]', b'expect_ids: [999]')
        altered = prepare(ingest(changed, 'two.yaml'), encode)[1]
        self.assertEqual([r['input'] for r in records], [r['input'] for r in altered])
        held = raw.replace(b'method: HEAD', b'method: UNKNOWN')
        report, records = prepare(ingest(held, 'held.yaml'), encode)
        self.assertEqual(records, [])
        self.assertEqual([s['local_dispatch'] for s in report['tests'][0]['stages']], ['held', 'held'])

    def test_failed_source_retained(self):
        original = ingest(b'invalid: [', 'broken.yaml')
        report, records = prepare(original, encode)
        self.assertEqual(report['original'], original)
        self.assertEqual(records, [])
        self.assertEqual(report['official_execution'], 'held')

    def test_links_keep_actual_identity_transaction_and_failure(self):
        report, records = prepare(ingest(SIMPLE, 'ordinary.yaml'), encode)
        execution = {'records': [{'identity': records[0]['identity'], 'execution_ordinal': 0,
                                  'dispatch': 'held_incomplete_execution'}],
                     'clients': {'rust': {'dispatch': 'observed', 'returncode': 7,
                                          'transactions': [{'transaction_ids': ['actual-tx'], 'phases': ['CONNECTION']}]},
                                 'native': {'dispatch': 'held_launch_error', 'returncode': None}}}
        before = copy.deepcopy(execution)
        link(report, execution)
        self.assertEqual(execution, before)
        stage = report['tests'][0]['stages'][0]
        self.assertEqual(stage['execution']['dispatch'], 'held_incomplete_execution')
        self.assertEqual(stage['clients']['rust']['transaction']['transaction_ids'], ['actual-tx'])
        self.assertEqual(stage['clients']['rust']['returncode'], 7)
        self.assertIsNone(stage['clients']['native']['transaction'])
        self.assertEqual(stage['expectations'], 'held')

    def test_cli_archives_all_source_and_nonselected_stages(self):
        with tempfile.TemporaryDirectory() as temp:
            root, output = Path(temp) / 'sources', Path(temp) / 'out'
            root.mkdir()
            (root / 'ordinary.yaml').write_bytes(SIMPLE)
            (root / 'broken.yaml').write_bytes(b'invalid: [')
            (root / 'unreviewed.yaml').write_bytes(SIMPLE.replace(b'/get', b'/unreviewed'))
            process = subprocess.run([sys.executable, str(Path(__file__).with_name('local_profile.py')),
                                      str(root), str(output)], capture_output=True, check=False)
            self.assertEqual(process.returncode, 0, process.stderr)
            result = json.loads((output / 'mapping.json').read_bytes())
            self.assertEqual(result['source_file_count'], 3)
            self.assertEqual(result['source_test_count'], 2)
            self.assertEqual(result['local_ready_count'], 1)
            self.assertEqual(len(result['files']), 3)
            self.assertTrue(all('original' in r for r in result['files']))
            self.assertEqual(json.loads((output / 'profile.json').read_bytes())['input'], PROFILE)
            self.assertFalse((output / 'execution').exists())


if __name__ == '__main__':
    unittest.main()
