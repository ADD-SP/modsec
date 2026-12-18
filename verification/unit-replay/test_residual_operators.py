import json
from pathlib import Path
import tempfile
import unittest

import paired_operators as pair
import residual_operators as residual


class ResidualOperators(unittest.TestCase):
    def test_exact_four_original_occurrences_and_source_fault(self):
        root = Path('/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests')
        rows, sources = residual.selected(root)
        self.assertEqual(len(rows), 4)
        self.assertEqual(len(sources), 2)
        self.assertEqual(rows[-1][1]['input'], r'\x00')
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory)
            (target / 'operators').mkdir()
            for source in sources:
                (target / source).write_bytes((root / source).read_bytes())
            (target / 'operators/geoLookup.json').write_text('[]')
            with self.assertRaisesRegex(ValueError, 'source_digest'):
                residual.selected(target)

    def test_failed_initialization_is_distinct_from_no_observation(self):
        import test_paired_operators as controls
        for matched in (0, 1):
            result = controls.result(f'initialized\t0\tobserved\t{matched}\n'.encode())
            observed = pair.parse(result, 'rust', 'local', '')
            self.assertIs(observed['initialized'], False)
            self.assertEqual(observed['matched'], bool(matched))
        for raw in (b'initialized\t2\tobserved\t0\n', b'initialized\t0\tobserved\t2\n'):
            with self.assertRaises(ValueError):
                pair.parse(controls.result(raw), 'rust', 'local', '')
