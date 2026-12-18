"""Registration integrity and opaque driver transport tests."""
import base64
import copy
import json
from pathlib import Path
import tempfile
import unittest
from types import SimpleNamespace
from unittest.mock import patch

import automake_registration as adapter


class RegistrationTests(unittest.TestCase):
    def setUp(self):
        self.root = Path('/opt/modsecurity-3.0.17')
        if not (self.root / adapter.SOURCE).is_file():
            self.skipTest('offline source unavailable')
        self.snapshot = adapter.snapshot(self.root)

    def test_complete_identity_and_absence(self):
        bound = adapter.bind(self.snapshot)
        self.assertEqual([m['original_ordinal_zero_based'] for m, _ in bound], list(range(4)))
        self.assertEqual(len({m['source_id'] for m, _ in bound}), 4)
        self.assertTrue(all(m['source_sha256'] == adapter.PIN and len(m['case_sha256']) == 64 for m, _ in bound))
        inventory = [json.loads(s) for s in adapter.replay.INVENTORY.read_text().split('\n') if s]
        self.assertEqual(len(inventory), 4336)
        self.assertEqual(len(adapter.missing_registrations(bound, inventory)), 4)

    def test_missing_duplicate_foreign_changed_and_self_consistent_tamper(self):
        mutations = []
        for records in ([], self.snapshot['sources'] * 2):
            bad = copy.deepcopy(self.snapshot)
            bad['sources'] = records
            mutations.append(bad)
        for field, value in [('source', '../foreign.json'), ('sha256', '0' * 64),
                             ('bytes_base64', '!invalid!'),
                             ('bytes_base64', base64.b64encode(b'[]').decode())]:
            bad = copy.deepcopy(self.snapshot)
            bad['sources'][0][field] = value
            mutations.append(bad)
        bad = copy.deepcopy(self.snapshot)
        bad['sources'][0].update(bytes_base64=base64.b64encode(b'[]').decode(), sha256=adapter.digest(b'[]'))
        mutations.append(bad)
        for bad in mutations:
            with self.subTest(mutation=mutations.index(bad)), self.assertRaises(ValueError):
                adapter.bind(bad)

    def test_changed_local_source_and_manifest_fail_closed(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / adapter.SOURCE
            path.parent.mkdir(parents=True)
            path.write_bytes(b'[]')
            with self.assertRaises(ValueError):
                adapter.snapshot(root)
            manifest = root / 'manifest.json'
            manifest.write_text('{}')
            with patch.object(adapter, 'MANIFEST', manifest), self.assertRaises(ValueError):
                adapter.bind(self.snapshot)

    def test_replay_preserves_individual_results_and_unrepresented_controls(self):
        bound = [(dict(source_id=str(i)), dict(name='streq', input='', param='',
                  ret=1, capture=0, output='', libinjection_override='synthetic-control'))
                 for i in range(4)]
        proc = SimpleNamespace(returncode=1, stdout=(b':test-result: PASS streq opaque\n' * 3
                                                    + b':test-result: FAIL streq opaque\n'))
        replies = [dict(returncode=0, stdout_base64=base64.b64encode(
                   b'result\t1\t' + str(i % 2).encode() + b'\t\n').decode()) for i in range(4)]
        with patch.object(adapter, 'snapshot', return_value={}), \
             patch.object(adapter, 'bind', return_value=bound), \
             patch.object(adapter.subprocess, 'run', return_value=proc), \
             patch.object(adapter.pair, 'invoke', side_effect=replies):
            results = adapter.execute(bound, self.root, Path('/synthetic-rust'), Path('/synthetic-official'))
        self.assertEqual([r['rust']['actual'] for r in results], [False, True, False, True])
        self.assertEqual([r['official']['actual'] for r in results], [True, True, True, False])
        self.assertEqual([r['rust']['boolean_assertion'] for r in results], ['fail', 'pass', 'fail', 'pass'])
        self.assertTrue(all(r['compatibility'] == 'not_assessed' for r in results))
        self.assertTrue(all(r['harness_controls'] == 'not_represented_by_rust_bridge' for r in results))

    def test_driver_order_and_distinct_predicates_on_synthetic_labels(self):
        bound = [(dict(source_id=str(i)), dict(name=name))
                 for i, name in enumerate(('Zulu', 'Alpha', 'Zulu', 'Alpha'))]
        raw = (b':test-result: PASS Alpha opaque\n:test-result: FAIL Alpha opaque\n'
               b':test-result: FAIL Zulu opaque\n:test-result: PASS Zulu opaque\n')
        self.assertEqual(adapter.official_statuses(raw, bound),
                         {'0': 'FAIL', '1': 'PASS', '2': 'PASS', '3': 'FAIL'})
        for invalid in (raw[:-38], raw.replace(b'Alpha', b'Foreign'), b''):
            with self.assertRaises(ValueError):
                adapter.official_statuses(invalid, bound)


if __name__ == '__main__':
    unittest.main()
