import json
from pathlib import Path
import tempfile
import unittest
import selection_crosswalk as s


class SelectionTests(unittest.TestCase):
    def test_map_vector_identity_and_order(self):
        files = {'operators/z.json': json.dumps([{'name': 'b'}, {'name': 'a'}, {'name': 'b'}]).encode(),
                 'transformations/a.json': b'[{"name":"t"}]',
                 'operators/nested/a.json': b'[{"name":"ignored-directory"}]'}
        rows = s.select(files)
        self.assertEqual([(r['source'], r['ordinal'], r['vector_index']) for r in rows],
                         [('operators/z.json', 1, 0), ('operators/z.json', 0, 0),
                          ('operators/z.json', 2, 1), ('transformations/a.json', 0, 0)])
        self.assertTrue(all(r['registration_receipt'] is None and r['execution_receipt'] is None for r in rows))

    def test_original_assertion_contract_is_not_internal_metadata(self):
        contract = s.assertion_contract({'type': 'op', 'capture': 1, 'output': 'pear', 're_groups': ['ignored']})
        self.assertEqual(contract['ret'], 'matched_boolean_assertion')
        self.assertEqual(contract['capture_observation'], 'TX.0_if_capture_enabled')
        self.assertEqual(contract['re_groups'], 'not_loaded_or_asserted')
        self.assertEqual(s.assertion_contract({'type': 'tfn', 'ret': 0})['ret'],
                         'not_asserted_constant_result_ret_1_is_diagnostic_only')
        self.assertIn('dispatch', s.assertion_contract({'type': 'unknown'}))

    def test_numeric_suffix_does_not_select_a_row(self):
        files = {'transformations/a.json': b'[{"name":"t"},{"name":"t"}]'}
        self.assertEqual(s.select(files, 'transformations/a.json:1'), s.select(files, 'transformations/a.json:999'))
        self.assertEqual(len(s.select(files, 'transformations')), 2)
        with self.assertRaises(ValueError):
            s.select(files, 'missing.json')

    def test_c_string_name_and_invalid_name(self):
        rows = s.select({'operators/a.json': b'[{"name":"a\\u0000b"}]'})
        self.assertEqual(rows[0]['map_key'], 'operators/a.json:a')
        for raw in (b'{}', b'[{}]', b'[null]'):
            with self.assertRaises(ValueError):
                s.select({'operators/a.json': raw})

    def test_pristine_complete_inventory_and_tamper_controls(self):
        manifest = json.loads((s.ROOT / 'verification/unit-inventory/sources.json').read_bytes())
        archive = Path('/opt/modsecurity-v3.0.17.tar.gz')
        files, audit = s.sources(archive, manifest)
        self.assertEqual(len(files), 64)
        self.assertEqual(len(s.select(files)), 4336)
        self.assertEqual(len(s.select(files, 'transformations/phpArgsNames.json')), 13)
        self.assertEqual(set(audit), set(s.AUDIT))
        for bad in (manifest[:-1], manifest + [manifest[0]], [dict(x, sha256='bad') for x in manifest]):
            with self.assertRaises(ValueError):
                s.sources(archive, bad)
        with tempfile.TemporaryDirectory() as directory:
            fake = Path(directory) / 'fake.tar.gz'
            fake.write_bytes(b'bad')
            with self.assertRaises(ValueError):
                s.sources(fake, manifest)


if __name__ == '__main__':
    unittest.main()
