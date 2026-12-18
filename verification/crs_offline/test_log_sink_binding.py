"""Marker-window known answers, pristine-source comparison and sink fault controls."""
import ast
import copy
import os
from pathlib import Path
import tempfile
import unittest

from explicit_execution import blob
from log_sink_binding import (SCRIPT, bind_report, bind_sink, marker_window,
                              source_receipt)

START = b'X-CRS-Test local-start:pear\n'
END = b'X-CRS-Test local-end:pear\n'


def observation(producer='native', rid=41):
    token = producer + '-pear'
    payload = (f'[unique_id "{token}"] [id "{rid}"]' if producer == 'native' else
               f'transaction_id: {token}, rule_id: {rid}, phase: 1, occurrence: 0,').encode()
    record = f'CALLBACK\t{token}\t1\t{rid}\t' + ('' if producer == 'native' else '0\t') + payload.hex()
    return {'transaction_id': token, 'callback_records': [record], 'callback_ids': [rid]}


def sink(obs, producer='native'):
    payload = bytes.fromhex(obs['callback_records'][0].split('\t')[-1]) + b'\n' if obs['callback_records'] else b''
    return {'producer': producer, 'identity': {'test': 0, 'stage': 0},
            'transaction_id': obs['transaction_id'], 'start': blob(START),
            'end': blob(END), 'raw': blob(START + payload + END)}


class WindowTests(unittest.TestCase):
    def test_normal_empty_and_order(self):
        self.assertEqual(marker_window(START + END, START, END), [])
        self.assertEqual(marker_window(b'old\n' + START + b'apple\npear\n' + END, START, END),
                         ['pear\n', 'apple\n'])

    def test_invalid_markers_and_truncation(self):
        for raw, start, end in [(START + b'apple\n', START, END),
                                (END + START, START, END),
                                (START + START + END, START, END),
                                (START + END + END, START, END),
                                (START + END, START, START),
                                (START + b'pear\r\n' + END, START, END),
                                (START + END, b'not-marker\n', END)]:
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                marker_window(raw, start, end)
        with self.assertRaises(UnicodeError):
            marker_window(START + b'\xff\n' + END, START, END)

    def test_against_pristine_window_without_importing_hooks(self):
        source_receipt()  # Pinned pristine file, never run its imports/fixtures/HTTP.
        tree = ast.parse(SCRIPT.read_bytes())
        reader = next(n for n in tree.body if isinstance(n, ast.ClassDef) and n.name == 'BackwardsReader')
        checker = next(n for n in tree.body if isinstance(n, ast.ClassDef) and n.name == 'FooLogChecker')
        method = next(n for n in checker.body if isinstance(n, ast.FunctionDef) and n.name == 'get_logs')
        scope = {'os': os}
        exec(compile(ast.Module(body=[reader, method], type_ignores=[]), str(SCRIPT), 'exec'), scope)
        # The only executed original definitions are the local file reader and
        # get_logs; find_marker/HttpUA/docker/pytest are never compiled or called.
        for content in (b'', b'apple\npear\n', b'a' * 9000 + b'\nplum\n'):
            raw = b'prior\n' + START + content + END
            with tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / 'error.log'
                path.write_bytes(raw)
                backwards = scope['BackwardsReader'](str(path))
                self.assertEqual(backwards.readline(), END)
                subject = type('LocalWindow', (), {})()
                subject.backwards_reader, subject.start_marker = backwards, START
                self.assertEqual(scope['get_logs'](subject), marker_window(raw, START, END))
                backwards.f.close()


class SinkTests(unittest.TestCase):
    def test_both_public_channels_and_observed_empty(self):
        for producer in ('native', 'rust'):
            obs = observation(producer)
            result = bind_sink(obs, producer, sink(obs, producer))
            self.assertEqual(result['ids'], [41])
            self.assertEqual(len(result['lines_newest_first']), 1)
            obs['callback_records'], obs['callback_ids'] = [], []
            self.assertEqual(bind_sink(obs, producer, sink(obs, producer))['ids'], [])

    def test_missing_extra_changed_reordered_and_wrong_transaction(self):
        obs = observation()
        original = sink(obs)
        payload = bytes.fromhex(obs['callback_records'][0].split('\t')[-1]) + b'\n'
        for replacement in (b'', payload * 2, payload.replace(b'41', b'42'), b'unrelated\n' + payload):
            bad = copy.deepcopy(original)
            bad['raw'] = blob(START + replacement + END)
            with self.assertRaises(ValueError):
                bind_sink(obs, 'native', bad)
        bad = copy.deepcopy(original)
        bad['transaction_id'] = 'other'
        with self.assertRaises(ValueError):
            bind_sink(obs, 'native', bad)
        bad = copy.deepcopy(original)
        bad['raw']['sha256'] = '0' * 64
        with self.assertRaises(ValueError):
            bind_sink(obs, 'native', bad)
        first, second = observation(), observation(rid=42)
        combined = {**first, 'callback_records': first['callback_records'] + second['callback_records'], 'callback_ids': [41, 42]}
        bad = sink(first)
        bad['raw'] = blob(START + bytes.fromhex(second['callback_records'][0].split('\t')[-1]) + b'\n' + payload + END)
        with self.assertRaises(ValueError):
            bind_sink(combined, 'native', bad)

    def test_report_preserves_originals_and_withheld_conditions(self):
        prefix = 'tag:yaml.org,2002:'
        scalar = lambda value: {'kind': 'scalar', 'tag': prefix + 'str', 'value': value}
        mapping = lambda entries: {'kind': 'mapping', 'tag': prefix + 'map', 'entries': entries}
        expected = mapping([(scalar('log'), mapping([(scalar('no_expect_id'),
                      {'kind': 'scalar', 'tag': prefix + 'int', 'value': '42'})]))])
        producers = {p: {'observation': observation(p)} for p in ('native', 'rust')}
        report = {'rows': [{'identity': {'test': 0, 'stage': 0}, 'association': 'bound_local_execution',
                            'original_expectation_present': True, 'original_expectation': expected,
                            'producers': producers}], 'official_assertions': 'held', 'compatibility': 'held'}
        sinks = [sink(observation(p), p) for p in ('native', 'rust')]
        result = bind_report(copy.deepcopy(report), sinks)
        self.assertEqual([p['local_sink']['result'] for p in result['rows'][0]['producers'].values()], ['pass', 'pass'])
        self.assertEqual(result['rows'][0]['original_expectation'], expected)
        self.assertEqual(result['official_assertions'], 'held')
        result = bind_report(copy.deepcopy(report), sinks[:1])
        self.assertIn('held', [p['local_sink']['result'] for p in result['rows'][0]['producers'].values()])
        with self.assertRaises(ValueError):
            bind_report(copy.deepcopy(report), sinks + [sinks[0]])
        with self.assertRaises(ValueError):
            bind_report(copy.deepcopy(report), sinks + [{**sinks[0], 'identity': {'test': 9}}])
        bad = copy.deepcopy(report)
        bad['rows'][0]['association'] = 'held'
        result = bind_report(bad, sinks)
        self.assertTrue(all(p['local_sink']['result'] == 'held' for p in result['rows'][0]['producers'].values()))


class OriginalBridgeTests(unittest.TestCase):
    def test_complete_original_bridge_and_cross_transaction_fault(self):
        from test_original_predicates import SOURCE, evidence
        from original_predicates import score
        bindings, execution = evidence()
        scored = score(SOURCE, 'synthetic.yaml', bindings, execution)
        sinks = []
        for row in scored['rows']:
            for producer, measured in row['producers'].items():
                item = sink(measured['observation'], producer)
                item['identity'] = row['identity']
                sinks.append(item)
        result = bind_report(copy.deepcopy(scored), sinks)
        self.assertEqual([v['local_sink']['result'] for row in result['rows']
                          for v in row['producers'].values()], ['pass'] * 4)
        # Identical empty callback sets must never collapse transaction identity.
        bad = copy.deepcopy(sinks)
        bad[-1]['transaction_id'] = bad[1]['transaction_id']
        result = bind_report(copy.deepcopy(scored), bad)
        self.assertEqual(result['rows'][1]['producers']['rust']['local_sink']['result'], 'held')
        self.assertEqual(result['official_assertions'], 'held')

    def test_runner_failure_keeps_evidence_and_never_writes_scores(self):
        from unittest.mock import patch
        from run_log_sink_kat import run
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / 'observations'
            with patch('run_log_sink_kat.execute', side_effect=ValueError('producer failed')):
                with self.assertRaisesRegex(ValueError, 'producer failed'):
                    run(output, Path('/not-executed-rust'), Path('/not-executed-native'))
            self.assertTrue((output / 'source.yaml').is_file())
            self.assertTrue((output / 'bindings.json').is_file())
            self.assertFalse((output / 'scores.json').exists())


if __name__ == '__main__':
    unittest.main()
