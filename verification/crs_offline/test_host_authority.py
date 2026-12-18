"""Known-answer configuration authority and fail-closed fault controls."""
import base64
import copy
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from host_authority import FILES, collect, load, resolve


class AuthorityTests(unittest.TestCase):
    def sources(self):
        return {
            FILES[0]: b'''env:
  GO_FTW_VERSION: '2.3.0'
jobs:
  regression:
    strategy:
      matrix:
        include:
          - target: modsec3-nginx
            overrides: nginx-overrides.yaml
''',
            FILES[1]: ('''x-common: &common
  PORT: '8080'
  MODSEC_RULE_ENGINE: DetectionOnly
services:
  modsec3-nginx:
    image: local/server@sha256:SERVER
    environment:
      <<: *common
      NGINX_WORKER_PROCESSES: '1'
    ports: ['80:8080']
    entrypoint: ['do-not-execute']
  backend:
    image: local/backend:0.3.0@sha256:BACKEND
    command: ['--port', '80']
'''.replace('SERVER', 'a' * 64).replace('BACKEND', 'b' * 64)).encode(),
            FILES[2]: b'ftw==1.3.0\n',
            'tests/regression/nginx-overrides.yaml': b'version: v0.0.0\nmeta:\n  engine: libmodsecurity3\ntest_overrides: []\n',
        }

    def test_selected_version_not_legacy_and_merge_environment(self):
        sources = self.sources()
        before = copy.deepcopy(sources)
        report = resolve(sources, 'modsec3-nginx')
        self.assertEqual(sources, before)
        self.assertEqual(report['selection']['go_ftw_version'], '2.3.0')
        self.assertEqual(report['legacy_requirements'], 'ftw==1.3.0\n')
        self.assertEqual(report['configured']['environment'], {
            'PORT': '8080', 'MODSEC_RULE_ENGINE': 'DetectionOnly',
            'NGINX_WORKER_PROCESSES': '1'})
        self.assertEqual(report['configured']['backend_command'], ['--port', '80'])
        self.assertEqual(report['configured']['entrypoint'], ['do-not-execute'])
        self.assertEqual(set(report['missing_contracts']), {'request', 'response', 'connector', 'association'})
        for field in ('dispatch', 'official_assertions', 'compatibility', 'request_defaults', 'response_HEAD', 'lifecycle'):
            self.assertEqual(report[field], 'held')

    def test_expectation_overrides_never_change_contract(self):
        sources = self.sources()
        before = resolve(sources, 'modsec3-nginx')
        sources['tests/regression/nginx-overrides.yaml'] += b'output: {status: 599}\n'
        self.assertEqual(resolve(sources, 'modsec3-nginx'), before)

    def test_missing_duplicate_target_and_unpinned_images_rejected(self):
        for key, old, new in [
            (FILES[0], b'modsec3-nginx', b'other'),
            (FILES[0], b"'2.3.0'", b'null'),
            (FILES[0], b'nginx-overrides.yaml', b'../../other.yaml'),
            (FILES[1], ('@sha256:' + 'a' * 64).encode(), b':latest'),
            (FILES[1], b'environment:\n', b'environment: []\n    ignored:\n'),
        ]:
            sources = self.sources()
            sources[key] = sources[key].replace(old, new)
            with self.subTest(new=new), self.assertRaises((ValueError, KeyError)):
                resolve(sources, 'modsec3-nginx')
        sources = self.sources()
        sources[FILES[0]] += b'          - target: modsec3-nginx\n            overrides: nginx-overrides.yaml\n'
        with self.assertRaises(ValueError):
            resolve(sources, 'modsec3-nginx')
        with self.assertRaises(ValueError):
            resolve(self.sources(), 'unspecified')

    def test_parser_duplicate_tags_multidocument_and_limits(self):
        for raw in (b'x: one\nx: two\n', b'!!python/object/apply:os.system [false]',
                    b'x: !unknown value', b'---\nx: 1\n---\nx: 2\n',
                    b'x: &cycle {again: *cycle}', b'x: 2026-01-01',
                    b'x: ' + b'[' * 41 + b']' * 41,
                    b'x: ' + b'a' * (4 * 1024 * 1024)):
            with self.subTest(prefix=raw[:30]), self.assertRaises(Exception):
                load(raw)

    def test_actual_cli_archives_raw_and_does_not_execute_entrypoint(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name, raw in self.sources().items():
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(raw)
            report = collect(root, 'modsec3-nginx')
            self.assertEqual(report['errors'], [])
            for name, raw in self.sources().items():
                self.assertEqual(base64.b64decode(report['sources'][name]['base64']), raw)
            command = [sys.executable, str(Path(__file__).with_name('host_authority.py')),
                       str(root), str(root / 'receipt.json'), '--target', 'modsec3-nginx']
            process = subprocess.run(command, capture_output=True)
            self.assertEqual(process.returncode, 0, process.stderr)
            # The exclusive output mode preserves earlier evidence.
            self.assertNotEqual(subprocess.run(command, capture_output=True).returncode, 0)

    def test_missing_bad_symlink_and_absent_parser_faults_remain_held(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self.assertTrue(collect(root, 'modsec3-nginx')['errors'])
            for name, raw in self.sources().items():
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(raw)
            with patch('host_authority.load', side_effect=ImportError('parser absent')):
                report = collect(root, 'modsec3-nginx')
                self.assertTrue(report['errors'])
                self.assertEqual(len(report['sources']), 3)
                self.assertEqual(report['dispatch'], 'held')
            path = root / FILES[0]
            bad = b'env: [\n'
            path.write_bytes(bad)
            report = collect(root, 'modsec3-nginx')
            self.assertTrue(report['errors'])
            self.assertEqual(base64.b64decode(report['sources'][FILES[0]]['base64']), bad)
            path.unlink()
            path.symlink_to(root / FILES[1])
            report = collect(root, 'modsec3-nginx')
            self.assertTrue(report['errors'])
            self.assertEqual(report['dispatch'], 'held')


if __name__ == '__main__':
    unittest.main()
