import copy
import unittest
from pathlib import Path
from full_profile_evidence import build, tree_digest

class FullProfileEvidenceTests(unittest.TestCase):
    def fixture(self):
        crs = Path('/opt/owasp-crs-4.31.0')
        rows = [crs / 'crs-setup.conf.example', *sorted((crs / 'rules').glob('*.conf'))]
        fingerprint, _ = tree_digest(crs)
        return {'status': 'observed', 'tree_fingerprint': fingerprint, 'ordered_configuration_sources': [
            {'path': str(p.resolve()), 'sha256': __import__('hashlib').sha256(p.read_bytes()).hexdigest(), 'size': p.stat().st_size}
            for p in rows], 'rust_read_receipt': {'status': 'observed', 'paths': [str(p.resolve()) for p in rows]}}

    def test_positive_local_tree_and_reference(self):
        receipt = self.fixture()
        result = build(receipt)
        self.assertEqual(result['status'], 'observed', result['failures'])
        self.assertEqual(result['source_tree']['files'], 682)
        self.assertFalse(result['profile_provenance']['tree_to_commit_cryptographic_binding'])
        self.assertIn('not exposed', result['coverage']['native_per_file_reads'])

    def test_missing_ordered_read_receipt_fails(self):
        receipt = self.fixture()
        receipt['rust_read_receipt']['paths'].pop()
        self.assertEqual(build(receipt)['status'], 'held')

    def test_tampered_source_hash_fails(self):
        receipt = self.fixture()
        receipt['ordered_configuration_sources'][3]['sha256'] = '0' * 64
        self.assertEqual(build(receipt)['status'], 'held')

    def test_missing_null_and_mismatched_tree_fingerprint_fail(self):
        for value in ('missing', None, '0' * 64):
            receipt = self.fixture()
            if value == 'missing':
                receipt.pop('tree_fingerprint')
            else:
                receipt['tree_fingerprint'] = value
            self.assertEqual(build(receipt)['status'], 'held', repr(value))

    def test_incomplete_or_held_startup_fails(self):
        receipt = self.fixture()
        receipt['ordered_configuration_sources'].pop()
        receipt['status'] = 'held'
        self.assertEqual(build(receipt)['status'], 'held')

    def test_tree_digest_stable(self):
        digest, count = tree_digest(Path('/opt/crs-reference'))
        self.assertEqual(len(digest), 64)
        self.assertGreater(count, 0)

if __name__ == '__main__':
    unittest.main()
