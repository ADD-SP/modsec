import json
from pathlib import Path
import tempfile
import unittest

import registration


class RegistrationTests(unittest.TestCase):
    def test_distinguishes_native_default_from_automake_files_and_occurrences(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'test/unit').mkdir(parents=True)
            (root / 'test/common').mkdir()
            cases = root / 'test/test-cases'
            for sub in ('secrules-language-tests/operators', 'secrules-language-tests/transformations', 'unit', 'regression'):
                (cases / sub).mkdir(parents=True)
            (root / 'test/unit/unit.cc').write_text('default_test_path = "test-cases/secrules-language-tests/operators"; test.load_tests(); if (test.target == default_test_path) test.load_tests("test-cases/secrules-language-tests/transformations");')
            (root / 'test/common/modsecurity_test.cc').write_text('load_tests(this->target); load_test_json(path + "/" + filename);')
            names = ['secrules-language-tests/operators/op.json', 'secrules-language-tests/transformations/t.json', 'unit/native-only.json', 'regression/reg.json']
            for name in names:
                (cases / name).write_text(json.dumps([{}, {}]))
            (root / 'test/test-suite.in').write_text('TESTS+=' + 'test/test-cases/' + names[2] + '\nTESTS+=' + 'test/test-cases/' + names[3] + '\n')
            native, other, automake = registration.inventory(root)
            self.assertEqual([p.name for p, _ in native], ['op.json', 't.json'])
            self.assertEqual([n for _, n in native], [2, 2])
            self.assertEqual(len(other), 2)
            self.assertEqual([p.name for p, _ in automake], ['native-only.json', 'reg.json'])


if __name__ == '__main__':
    unittest.main()
