"""Known-answer provenance controls: no HTTP host or upstream defaults."""
import copy
import unittest

from reader import ingest, PREFIX
from wire_adapter import bind, field_provenance
from explicit_execution import encode
from test_wire_adapter import SOURCE, host


class ProvenanceTests(unittest.TestCase):
    def stage(self, raw=SOURCE):
        record = ingest(raw, 'ordinary.yaml')
        self.assertEqual(record['status'], 'ingested')
        return record, record['tests'][0]['stages'][0]

    def test_declared_spans_and_local_values_are_distinct(self):
        record, stage = self.stage()
        before = copy.deepcopy(record)
        report, records = bind(record, [host(stage)], encode)
        row = report['tests'][0]['stages'][0]
        provenance = row['field_provenance']
        body = provenance['body']
        self.assertEqual(body['source_field'], 'data')
        self.assertEqual(body['local_value_origin'], 'declared_projection')
        self.assertEqual(body['scalar_state'], 'nonempty')
        self.assertEqual(SOURCE[body['span']['start_byte']:body['span']['end_byte']], b'pear')
        self.assertEqual(provenance['response_status']['local_value_origin'], 'explicit_local_binding')
        self.assertEqual(provenance['headers']['kind'], 'mapping')
        self.assertTrue(all(v['upstream_serialization'] == 'held' for v in provenance.values()))
        self.assertEqual(row['wire_serialization'], 'not_reconstructed_public_api_inputs_only')
        self.assertEqual(records[0]['input']['body'], b'pear'.hex())
        self.assertEqual(record, before)

    def test_absent_empty_and_null_not_conflated(self):
        for declaration, presence, state in [(b'', 'absent', None),
                (b'          data: ""\n', 'present', 'empty'),
                (b'          data: null\n', 'present', 'null')]:
            raw = SOURCE.replace(b'          data: pear\n', declaration)
            record, stage = self.stage(raw)
            body = field_provenance(stage)['body']
            self.assertEqual(body['presence'], presence)
            self.assertEqual(body.get('scalar_state'), state)
            if state == 'null':
                self.assertEqual(body['tag'], PREFIX + 'null')
            report, records = bind(record, [], encode)
            self.assertEqual(records, [])
            observed = report['tests'][0]['stages'][0]['field_provenance']['body']
            self.assertEqual(observed, body)
            self.assertNotIn('local_value_origin', observed)

    def test_invalid_projection_preserves_typed_evidence(self):
        record, stage = self.stage(SOURCE.replace(b'data: pear', b'data: 42'))
        report, records = bind(record, [], encode)
        row = report['tests'][0]['stages'][0]
        self.assertEqual(records, [])
        self.assertEqual(row['field_provenance']['body']['tag'], PREFIX + 'int')
        self.assertIn('unsupported scalar', row['reason'])
        self.assertEqual(row['field_provenance'], field_provenance(stage))

    def test_explicit_empty_is_not_an_absent_default(self):
        record, stage = self.stage(SOURCE.replace(b'data: pear', b'data: ""'))
        binding = host(stage)
        report, records = bind(record, [binding], encode)
        self.assertEqual(records[0]['input']['body'], '')
        body = report['tests'][0]['stages'][0]['field_provenance']['body']
        self.assertEqual(body['local_value_origin'], 'declared_projection')
        self.assertEqual(body['scalar_state'], 'empty')
        binding['input']['body'] = b'pear'.hex()
        report, records = bind(record, [binding], encode)
        self.assertEqual(records, [])
        self.assertIn('conflicts', report['tests'][0]['stages'][0]['reason'])


if __name__ == '__main__':
    unittest.main()
