"""Synthetic ordinary KAT and fail-closed controls for the current paired ledger."""
import base64
import copy
import json
import os
import unittest

import current_unit as suite


def fixture(category='operators', ordinal=0):
    case = (dict(type='op', name='contains', input='pear', param='ear', ret=1) if category == 'operators'
            else dict(type='tfn', name='lowercase', input='PEAR', output='pear', ret=0))
    raw = json.dumps([case]).encode()
    source = category + '/fruit.json'
    digest = suite.transforms.digest(raw)
    declaration = dict(category=category, source=source, ordinal=ordinal,
                       source_sha256=digest, case=case, raw_source=raw)
    def call(argv, request):
        if category == 'operators':
            if argv == ['native']:
                fields = [bytes.fromhex(x).decode() for x in request.decode().strip().split('\t')]
                output = f'{fields[0]}\t70656172\t1\tMATCH\t\t\n'
            else:
                output = 'observed\t1\n'
        elif argv == ['native']:
            fields = [bytes.fromhex(x).decode() for x in request.decode().strip().split('\t')]
            output = f'{fields[0]}\t50454152\tOK\t70656172\n'
        else:
            output = '70656172\n'
        return dict(returncode=0, stdout_base64=base64.b64encode(output.encode()).decode(), stderr_base64='')
    if category == 'operators':
        meta = dict(source=source, original_ordinal_zero_based=ordinal, source_sha256=digest)
        record = suite.operators.execute(meta, case, ['rust'], ['native'], call)
    else:
        record = suite.transforms.execute(dict(source=source, ordinal=ordinal, case=case), raw, ['rust'], ['native'], call)
    return declaration, (category, record)


class CurrentUnitTests(unittest.TestCase):
    @unittest.skipUnless(os.environ.get('UNIT_RUST') and os.environ.get('UNIT_NATIVE'), 'real clients not configured')
    def test_real_operator_known_answers_and_transport_faults(self):
        rust, native = [os.environ['UNIT_RUST']], [os.environ['UNIT_NATIVE']]
        cases = [('contains', 'pear', 'ear', 1), ('contains', 'pear', 'plum', 0),
                 ('validateByteRange', 'A', '65,xxx,66', 0),
                 ('validateByteRange', 'B', '65,xxx,66', 1),
                 ('geoLookup', 'ordinary', 'cloth', 0)]
        for i, (name, inp, param, ret) in enumerate(cases):
            meta = dict(source='synthetic/fruit.json', original_ordinal_zero_based=i, source_sha256=None)
            row = suite.operators.execute(meta, dict(type='op', name=name, input=inp, param=param, ret=ret), rust, native)
            self.assertIs(row['compatible'], True, row)
            self.assertTrue(all(row[side]['boolean_assertion'] == 'pass' for side in ('native', 'rust')))
        for request in (b'bad\n', b'zz\t00\n'):
            result = suite.operators.invoke(native, request)
            self.assertEqual(result['returncode'], 2)
            self.assertEqual(base64.b64decode(result['stdout_base64']), b'')

    def test_value_identity_siblings_and_categories(self):
        pairs = [fixture(), fixture(ordinal=1), fixture('transformations')]
        rows = suite.account([p[0] for p in pairs], [p[1] for p in reversed(pairs)])
        self.assertEqual(suite.summarize(rows)['compatible'], 3)
        self.assertEqual([r['identity']['ordinal'] for r in rows], [0, 1, 0])
        self.assertTrue(all(r['state'] == 'paired' for r in rows))

    def test_duplicates_orphans_source_and_request_tampering(self):
        declaration, record = fixture()
        for declarations, records in [([declaration] * 2, [record]), ([declaration], [record] * 2),
                                      ([], [record])]:
            with self.assertRaises(ValueError):
                suite.account(declarations, records)
        for key, value in [('source_sha256', 'stale'), ('compatible', False)]:
            bad = copy.deepcopy(record)
            bad[1][key] = value
            with self.assertRaises(ValueError):
                suite.account([declaration], [bad])
        bad = copy.deepcopy(record)
        bad[1]['rust']['request_base64'] = ''
        with self.assertRaises(ValueError):
            suite.account([declaration], [bad])

    def test_omission_not_pass(self):
        declaration, _ = fixture()
        rows = suite.account([declaration], [])
        summary = suite.summarize(rows)
        self.assertEqual(summary['omissions'], {'missing_producer_record': 1})
        self.assertFalse(summary['full_UNIT_completed'])
        self.assertIsNone(rows[0]['compatible'])

    def test_raw_fault_cannot_keep_forged_pass(self):
        declaration, record = fixture()
        bad = copy.deepcopy(record)
        bad[1]['native']['returncode'] = 2
        with self.assertRaises(ValueError):
            suite.account([declaration], [bad])

    def test_same_wrong_outputs_still_compatible_and_failed(self):
        declaration, record = fixture('transformations')
        # Change only the synthetic expectation, regenerate it without passing
        # expected bytes into either client. Both actually return lowercase.
        declaration['case']['output'] = 'plum'
        raw = json.dumps([declaration['case']]).encode()
        declaration.update(raw_source=raw, source_sha256=suite.transforms.digest(raw))
        old = record[1]
        def call(argv, request):
            return {k: old[argv[0]][k] for k in ('returncode', 'stdout_base64', 'stderr_base64')}
        row = suite.transforms.execute(dict(source=declaration['source'], ordinal=0, case=declaration['case']),
                                       raw, ['rust'], ['native'], call)
        rows = suite.account([declaration], [('transformations', row)])
        summary = suite.summarize(rows)
        self.assertEqual(summary['compatible'], 1)
        self.assertEqual(len(summary['unexpected_official']), 1)
        self.assertEqual(summary['assertions']['native'], {'output_assertion:fail': 1})


if __name__ == '__main__':
    unittest.main()
