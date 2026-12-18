"""Known-answer and execution-fault controls for this temporary paired runner."""
import pathlib
import unittest
namespace = {}
exec(pathlib.Path(__file__).with_name('replay.py').read_text().split('p = argparse.ArgumentParser()')[0], namespace)
equivalent = namespace['equivalent']

class ComparisonControls(unittest.TestCase):
    def test_identical_complete(self):
        sample = b'LOAD\tOK\n' + b'STAGE\t0\n' * 10
        self.assertTrue(equivalent(sample, sample, {'native': 0, 'rust': 0}))
        self.assertFalse(equivalent(sample, sample + b'CALL\tchanged\n', {'native': 0, 'rust': 0}))
        self.assertFalse(equivalent(sample, sample, {'native': 1, 'rust': 0}))
    def test_missing_and_rejected_are_not_passes(self):
        for sample in (b'', b'LOAD\tERR\n', b'LOAD\tOK\nSTAGE\t0\n'):
            self.assertFalse(equivalent(sample, sample, {'native': 0, 'rust': 0}))

if __name__ == '__main__':
    unittest.main()
