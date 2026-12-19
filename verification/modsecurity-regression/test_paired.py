"""Independent known-answer/error controls for the original paired adapter."""
import os
import copy
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
import paired
import execute
from test_execute import fixture, record, BINARY, ROOT


class AdmissionTests(unittest.TestCase):
    def test_ordinary_log_record_frames_preserve_occurrences_and_presence(self):
        frames = [
            ['ordinary_log_record', '8', '2', '41', '72756c65', '+', '-'],
            ['ordinary_log_record', '8', '2', '42', '72756c65', '+70656172', '+'],
        ]
        records = paired.parse_ordinary_log_records(frames)
        self.assertEqual([r['rule_id'] for r in records], [41, 42])
        self.assertEqual(records[0]['message'], '')
        self.assertIsNone(records[0]['data'])
        self.assertEqual(records[1]['message'], 'pear')
        self.assertEqual(records[1]['data'], '')
        for malformed in (frames[:1] + [frames[1][:-1]],
                          [frames[0][:5] + ['?'] + frames[0][6:]],
                          [frames[0][:1] + ['not-an-int'] + frames[0][2:]]):
            with self.subTest(malformed=malformed), self.assertRaisesRegex(ValueError, 'ordinary_log_record_frame'):
                paired.parse_ordinary_log_records(malformed)

    def test_ordinary_record_predicate_known_answers_do_not_claim_rendering(self):
        actual = dict(kind='execution', http_code=200, error=None,
                      ordinary_log_records=[dict(message='fruit pear', data=None)])
        pcre = lambda pattern, subject: pattern in subject
        positive = paired.assertions({'error_log': 'pear'}, actual, 'rust', pcre)['error_log']
        negative = paired.assertions({'error_log': 'apple'}, actual, 'rust', pcre)['error_log']
        self.assertEqual(positive['outcome'], 'passed')
        self.assertEqual(negative['outcome'], 'failed')
        self.assertFalse(positive['compatibility_claim'])
        unavailable = dict(kind='execution', http_code=200, error=None)
        held = paired.assertions({'error_log': 'pear'}, unavailable, 'rust', pcre)['error_log']
        self.assertEqual(held['outcome'], 'held')
        self.assertEqual(held['reason'], 'server_log_rendering_unavailable')

    def test_ordinary_log_predicate_family_and_empty_vs_unavailable(self):
        pcre = lambda pattern, subject: pattern in subject
        captured_empty = dict(kind='execution', http_code=200, error=None,
                              ordinary_log_records=[])
        unavailable = dict(kind='execution', http_code=200, error=None)
        self.assertEqual(paired.assertions({'error_log': 'missing'}, captured_empty,
                                           'rust', pcre)['error_log']['outcome'], 'failed')
        check = paired.assertions({'error_log': 'missing'}, unavailable,
                                  'rust', pcre)['error_log']
        self.assertEqual(check['outcome'], 'held')
        self.assertIsNone(check['ordinary_record_predicate']['matched'])

    def test_common_predicate_contract_scores_both_endpoint_channels(self):
        pcre = lambda pattern, subject: pattern in subject
        for side in ('native', 'rust'):
            positive = paired.assertions({'error_log': 'pear'},
                dict(kind='execution', http_code=200, error='fruit pear'), side, pcre)['error_log']
            negative = paired.assertions({'error_log': 'apple'},
                dict(kind='execution', http_code=200, error='fruit pear'), side, pcre)['error_log']
            empty = paired.assertions({'error_log': 'pear'},
                dict(kind='execution', http_code=200, error='', ordinary_log_records=[]), side, pcre)['error_log']
            absent = paired.assertions({'error_log': 'pear'},
                dict(kind='execution', http_code=200, error=None), side, pcre)['error_log']
            self.assertEqual((positive['outcome'], negative['outcome'], empty['outcome'], absent['outcome']),
                             ('passed', 'failed', 'failed', 'held'))

    def test_in_memory_include_map_kats_and_receipt_order(self):
        expand = paired.expand_include_source_map
        rules, receipts = expand(['SecRuleEngine On', 'Include rules/main.conf'], {
            'allowed': ['rules/main.conf', 'rules/child.conf'],
            'sources': {'rules/main.conf': 'Include rules/child.conf',
                        'rules/child.conf': 'SecRule REQUEST_METHOD "@streq GET" "id:991,phase:1,pass"'}})
        self.assertEqual(receipts, ['rules/main.conf', 'rules/child.conf'])
        self.assertEqual(rules[-1], 'SecRule REQUEST_METHOD "@streq GET" "id:991,phase:1,pass"')
        base = {'allowed': ['rules/missing.conf'], 'sources': {}}
        with self.assertRaisesRegex(ValueError, 'include_missing'):
            expand(['Include rules/missing.conf'], base)
        with self.assertRaisesRegex(ValueError, 'include_outside_map'):
            expand(['Include secret.conf'], {'allowed': [], 'sources': {}})
        with self.assertRaisesRegex(ValueError, 'include_invalid_name'):
            expand(['Include ../secret.conf'], {'allowed': ['../secret.conf'], 'sources': {'../secret.conf': 'x'}})

    def test_malformed_include_like_directives_fail_closed(self):
        expand = paired.expand_include_source_map
        mapping = {'allowed': [], 'sources': {}}
        for directive in ('Include /etc/passwd', 'Include a//b',
                          r'Include a\\b',
                          'Include a.conf extra', 'Include'):
            with self.subTest(directive=directive):
                with self.assertRaisesRegex(ValueError, 'include_invalid_directive'):
                    expand([directive], mapping)
        # Directives outside this bounded subset are not accidentally
        # rejected when they are ordinary comments/rules, while valid names
        # retain their expansion and encounter-order receipts.
        rules, receipts = expand(['# Include /etc/passwd',
                                  'Include dir/a.conf'],
                                 {'allowed': ['dir/a.conf'],
                                  'sources': {'dir/a.conf': 'SecMarker PEAR'}})
        self.assertEqual(rules, ['# Include /etc/passwd', 'SecMarker PEAR'])
        self.assertEqual(receipts, ['dir/a.conf'])

    def test_pure_local_rules_admitted_and_effects_conditions_held(self):
        case = fixture(['SecRuleEngine On', 'SecRule ARGS_GET:fruit "@streq pear" "id:51,phase:2,pass,setvar:tx.fruit=pear"'])
        self.assertIsNone(paired.eligibility(case))
        for rule in ['Include local.conf', 'SecAction "id:1,exec:local"', 'SecRule ARGS "@pmFromFile words" "id:1"', 'SecAction "id:1,setvar:global.fruit=pear"', 'SecRuleScript local.lua', 'SecAuditLog /tmp/local', 'SecRule ARGS "@inspectFile local" "id:1"', 'SecAction "id:1,ctl:requestBodyProcessor=XML"']:
            bad = copy.deepcopy(case); bad['rules'] = [rule]
            self.assertIsNotNone(paired.eligibility(bad), rule)
        for change in [{'resource':'lua'}, {'enabled':0}, {'version_min':999999}, {'request':{'http_version':1.1}}, {'server':{'hostname':'fruit'}}, {'request':{'headers':[['Content-Type','multipart/form-data']]}}]:
            bad = copy.deepcopy(case); bad.update(change)
            self.assertIsNotNone(paired.eligibility(bad))

    def test_local_ip_lifetime_capability_positive_and_persistence_negative_kats(self):
        rules = ['SecRuleEngine On',
                 "SecAction \"initcol:ip='127.0.0.1',id:5000,phase:1\"",
                 'SecRule ARGS "@rx value" "id:5001,phase:2,setvar:ip.mycount1=100,expirevar:ip.mycount1=60,pass"',
                 'SecRule &IP:mycount1 "@eq 1" "id:5002,phase:2,pass,log,msg:\'mycount1 is %{ip.mycount1}\'"']
        self.assertIsNone(paired.eligibility(fixture(rules)))
        immediate = copy.deepcopy(rules)
        immediate[2] = immediate[2].replace('=60', '=0')
        self.assertIsNone(paired.eligibility(fixture(immediate)))
        for unsafe in (
            "SecAction \"initcol:global='x',id:1,phase:1\"",
            "SecAction \"initcol:resource='x',id:1,phase:1\"",
            'SecAction "setsid:sess1234,id:1,phase:1"',
            'SecAction "expirevar:ip.x=%{TX.ttl},id:1,phase:1"',
            'SecAction "expirevar:ip.x=-1,id:1,phase:1"',
        ):
            with self.subTest(unsafe=unsafe):
                self.assertIsNotNone(paired.eligibility(fixture([unsafe])))

    def test_issue_2296_dynamic_tx_regex_within_admission_and_refusals(self):
        from test_execute import fixture
        rules = [
            'SecRuleEngine On',
            'SecAction "id:1,phase:1,setvar:\'TX.restricted_headers=/name1/\'"',
            'SecRule REQUEST_HEADERS_NAMES "^.*$" "id:2,phase:2,setvar:\'tx.header_name_%{tx.0} =/%{tx.0}/\',deny,status:437,chain,capture"',
            'SecRule TX:/^header_name_/ "@within %{TX:/esTrictEd_headers/}" "setvar:\'tx.matched=1\'"',
        ]
        case = fixture(rules)
        # Whitespace around '=' is not part of the original syntax; use the
        # exact, unchanged original spelling for admission.
        case['rules'][2] = 'SecRule REQUEST_HEADERS_NAMES "^.*$" "id:2,phase:2,setvar:\'tx.header_name_%{tx.0} =/%{tx.0}/\',deny,status:437,chain,capture"'.replace(' =', '=')
        self.assertIsNone(paired.eligibility(case))
        for rule in ('SecRule TX:/../secret/ "@streq x" "id:1,phase:1,pass"',
                     'SecAction "id:1,exec:unsafe"',
                     'SecRule TX:/^x/ "@within %{ARGS:/bad/}" "id:1,phase:1,pass"'):
            refused = copy.deepcopy(case); refused['rules'] = [rule]
            self.assertIsNotNone(paired.eligibility(refused), rule)

    def test_lexical_version_requires_source_evidence_and_safe_expansion(self):
        case = fixture(['SecMarker FRUIT', 'SecRuleRemoveById 10 20-30',
                        'SecRule TX.fruit "@streq pear" "id:\'71\',phase:1,pass"'])
        case['request']['http_version'] = 1.1
        self.assertIsNone(paired.eligibility(case, '1.1'))
        for token in (None, '', '1.1\n', 'pear', '01.1', '1.10'):
            self.assertIsNotNone(paired.eligibility(case, token))
        for rule in ('SecRuleRemoveById /tmp/fruit', 'SecMarker FRUIT exec:local',
                     'SecAction "id:1,ctl:requestBodyProcessor=XML"'):
            bad = copy.deepcopy(case); bad['rules'] = [rule]
            self.assertIsNotNone(paired.eligibility(bad, '1.1'))

    def test_protocol_version_is_preserved_on_both_adapters(self):
        case = fixture(['SecRuleEngine On',
                        'SecRule REQUEST_PROTOCOL "@streq HTTP/1.0" "id:91,phase:1,pass,log,msg:\'v10\'"'])
        case['request']['http_version'] = 1.1  # immutable source records store this as a JSON number
        source = record(case)
        source['request_http_version_token'] = '1.0'
        prepared = execute.prepared_case(source)
        prepared['request']['http_version'] = source['request_http_version_token']
        native = paired.native_frame(prepared)
        rust = execute.bridge.frame(prepared)
        self.assertIn('312e30', native.splitlines())
        self.assertIn('312e30', rust)
        self.assertIsNone(paired.eligibility(source['metadata'], '1.0'))
        # The exact lexical version is part of the staged evidence; no float
        # formatting, defaulting, or unsupported version is accepted.
        self.assertNotEqual(native, paired.native_frame({**prepared, 'request': {**prepared['request'], 'http_version': '1.1'}}))
        for unsupported in (None, '1.1\n', 'HTTP/1.1'):
            self.assertIsNotNone(paired.eligibility(source['metadata'], unsupported))

    def test_body_cstring_chunks_duplicate_headers_and_immutable_source(self):
        case = fixture(); case['request']['body']=['pear\0ignored', 'apple']; case['request']['headers']=[['Fruit','a'],['Fruit','b']]
        r = record(case); before=copy.deepcopy(r)
        frame=paired.native_frame(paired.execute.prepared_case(r))
        self.assertIn('706561726170706c65',frame)
        self.assertEqual(r,before)

    def test_native_binary_diagnostics_are_lossless_pcre_subjects(self):
        raw = b'fruit \xff pear'
        frame = 'runtime\t' + b'ModSecurity v3.0.17'.hex() + '\nload\t-1\t\ndebug\t' + raw.hex() + '\nerror\t\n'
        actual = paired.native_observation(frame)
        self.assertEqual(actual['debug'].encode('utf-8', 'surrogateescape'), raw)
        actual.update(kind='execution', http_code=200)
        subjects=[]
        checks=paired.assertions({'debug_log':'pear'}, actual, 'native',
            lambda p,s: subjects.append(s) or p in s)
        self.assertEqual(checks['debug_log']['outcome'], 'passed')
        self.assertIn(raw,subjects)

    def test_partial_and_malformed_native_frames_rejected(self):
        for raw in ['', 'load\t1\t\n', 'unknown\tx\n', 'load\t1\t\ndebug\t\nerror\t\n']:
            with self.assertRaises(ValueError):paired.native_observation(raw)

    def test_predicates_do_not_become_engine_or_compatibility_success(self):
        a = dict(kind='execution', http_code=200, debug='pear', error='')
        checks = paired.assertions({'debug_log':'apple','http_code':418},a,'native',lambda p,s:p in s)
        self.assertEqual(checks['http_code']['outcome'],'failed')
        self.assertEqual(checks['debug_log']['outcome'],'failed')
        checks = paired.assertions({'debug_log':'apple'},a,'rust',lambda p,s:p in s)
        self.assertEqual(checks['debug_log']['outcome'],'failed')
        self.assertFalse(checks['debug_log']['compatibility_claim'])
        self.assertFalse(checks['debug_log']['predicate_matched'])
        checks = paired.assertions({'parser_error':'syntax'},dict(kind='load_rejection',parser_error='syntax error'),'native',lambda p,s:p in s)
        self.assertEqual(checks['parser_error']['outcome'],'passed')
        self.assertEqual(checks['http_code']['outcome'],'not_reached')


class PublicPairTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp=tempfile.TemporaryDirectory()
        cls.native=Path(cls.tmp.name)/'native'
        subprocess.run(['cargo','build','-p','modsec-reference-regression-replay','--locked'],cwd=ROOT,check=True,capture_output=True)
        flags=subprocess.check_output(['pkg-config','--cflags','--libs','modsecurity'],text=True).split()
        subprocess.run(['g++','-std=c++17','-Wall','-Wextra','-Werror',str(Path(paired.__file__).with_name('native.cpp')),*flags,'-o',str(cls.native)],check=True)

    @classmethod
    def tearDownClass(cls):cls.tmp.cleanup()

    def run_case(self, case, pcre=lambda p,s:p in s):
        original=record(case); before=copy.deepcopy(original)
        r=paired.replay(original,BINARY,self.native,pcre)
        self.assertEqual(original,before)
        return r

    def test_positive_and_wrong_expectation_are_scored_on_both_engines(self):
        r=self.run_case(fixture())
        self.assertEqual([r['sides'][s]['assertion'] for s in ('native','rust')],['passed','passed'])
        self.assertEqual(r['comparison']['phase_interventions'],'same')
        self.assertEqual(r['comparison']['coverage'],'partial')
        r=self.run_case(fixture(expected={'http_code':418}))
        self.assertEqual([r['sides'][s]['checks']['http_code']['outcome'] for s in ('native','rust')],['failed','failed'])

    def test_relative_executables_are_resolved_before_upstream_child_cwd(self):
        relative_rust = Path(os.path.relpath(BINARY, Path.cwd()))
        relative_native = Path(os.path.relpath(self.native, Path.cwd()))
        result = paired.replay(record(fixture()), relative_rust, relative_native)
        self.assertEqual([result['sides'][side]['assertion'] for side in ('native', 'rust')],
                         ['passed', 'passed'], result)

    def test_in_memory_include_expansion_is_executed_by_both_public_replays(self):
        rules, receipts = paired.expand_include_source_map(
            ['SecRuleEngine On', 'Include fixture/main.conf'],
            {'allowed': ['fixture/main.conf', 'fixture/child.conf'],
             'sources': {'fixture/main.conf': 'Include fixture/child.conf',
                         'fixture/child.conf': 'SecRule REQUEST_METHOD "@streq GET" "id:992,phase:1,deny,status:418"'}})
        self.assertEqual(receipts, ['fixture/main.conf', 'fixture/child.conf'])
        case = execute.prepared_case(record(fixture(rules, expected={'http_code': 418})))
        native = subprocess.run([str(self.native)], input=paired.native_frame(case), text=True,
                                capture_output=True, check=True)
        rust = subprocess.run([str(BINARY), '--regression-observation-contract'],
                              input=execute.bridge.frame(case) + '\n', text=True,
                              capture_output=True, check=True)
        self.assertEqual(paired.native_observation(native.stdout)['http_code'], 418)
        status, observation = rust.stdout.split('\t', 2)[:2]
        self.assertEqual(status, 'observed')
        self.assertEqual(execute.bridge.parse_observation(observation)['kind'], 'rejection')

    def test_replay_accepts_additive_map_and_returns_ordered_receipts(self):
        original = record(fixture(['SecRuleEngine On', 'Include fixture/main.conf'],
                                  expected={'http_code': 418}))
        original['include_source_map'] = {
            'allowed': ['fixture/main.conf', 'fixture/child.conf'],
            'sources': {'fixture/main.conf': 'Include fixture/child.conf',
                        'fixture/child.conf': 'SecRule REQUEST_METHOD "@streq GET" "id:993,phase:1,deny,status:418"'}}
        result = paired.replay(original, BINARY, self.native)
        self.assertEqual(result['include_source_map']['receipts'],
                         ['fixture/main.conf', 'fixture/child.conf'])
        self.assertEqual([result['sides'][side]['assertion'] for side in ('native', 'rust')],
                         ['passed', 'passed'])

    def test_replay_denies_missing_and_outside_map_before_engine_invocation(self):
        for include, source_map, diagnostic in (
            ('fixture/missing.conf', {'allowed': ['fixture/missing.conf'], 'sources': {}}, 'include_missing'),
            ('private.conf', {'allowed': [], 'sources': {'private.conf': 'SecRuleEngine On'}}, 'include_outside_map'),
        ):
            source = record(fixture(['SecRuleEngine On', 'Include ' + include]))
            source['include_source_map'] = source_map
            result = paired.replay(source, Path('/must/not/run'), Path('/must/not/run'))
            self.assertEqual(result['fault'], 'include_source_map_rejected')
            self.assertIn(diagnostic, result['diagnostic'])
            self.assertEqual(result['sides'], {})

    def test_ordinary_message_payload_and_tags_are_actually_compared(self):
        case = fixture(['SecRuleEngine On', 'SecRule REQUEST_METHOD "@streq GET" "id:52,phase:1,pass,log,msg:\'pear\',logdata:\'apple\',tag:\'apple\',tag:\'fruit\'"'])
        original = record(case)
        r = paired.replay(original, BINARY, self.native, ordinary_observations=True)
        self.assertEqual([r['sides'][side]['assertion'] for side in ('native', 'rust')],
                         ['passed', 'passed'])
        self.assertEqual(r['comparison']['ordinary_retained_message_phase_ids_and_payloads'],'same',r)
        self.assertTrue(r['sides']['native']['actual']['messages'])
        self.assertIn('70656172',r['sides']['native']['actual']['messages'][0])
        # End-to-end channel KAT: retain the original fixture assertion and
        # score independent positive/negative predicates on the measured records.
        for side in ('native', 'rust'):
            actual = r['sides'][side]['actual']
            original_checks = paired.assertions(case['expected'], actual, side,
                                                lambda pattern, subject: pattern in subject)
            self.assertEqual(original_checks['http_code']['outcome'], 'passed')
            positive = paired.assertions({'error_log': 'pear'}, actual, side,
                                         lambda pattern, subject: pattern in subject)['error_log']
            negative = paired.assertions({'error_log': 'ABSENT_KAT_93481'}, actual, side,
                                         lambda pattern, subject: pattern in subject)['error_log']
            self.assertEqual(positive['outcome'], 'passed', (side, positive, actual))
            self.assertEqual(negative['outcome'], 'failed', (side, negative, actual))
            self.assertFalse(positive['ordinary_record_predicate']['compatibility_claim'])
        # Empty and unavailable are different states: this transaction's
        # captured ordinary-record list is empty; a stripped observation is unavailable.
        no_log = paired.replay(record(fixture()), BINARY, self.native,
                               ordinary_observations=True)
        for side in ('native', 'rust'):
            actual = no_log['sides'][side]['actual']
            # Native exposes its captured empty rendered stream; Rust exposes
            # an empty structured occurrence list. Both are actual captures.
            self.assertTrue(actual.get('ordinary_log_records') == [] or
                            actual.get('error') == '')
            empty = paired.assertions({'error_log': 'ABSENT_KAT_93481'}, actual, side,
                                      lambda pattern, subject: pattern in subject)['error_log']
            self.assertEqual(empty['outcome'], 'failed')
            unavailable = dict(actual)
            unavailable.pop('ordinary_log_records', None)
            unavailable['error'] = None
            missing = paired.assertions({'error_log': 'ABSENT_KAT_93481'}, unavailable, side,
                                        lambda pattern, subject: pattern in subject)['error_log']
            self.assertEqual(missing['outcome'], 'held')
        wrong=copy.deepcopy(r['sides']['rust']['actual']);wrong['messages']=[];wrong['message_classifications']=[]
        self.assertEqual(paired.comparison(r['sides']['native']['actual'],wrong)['ordinary_retained_message_phase_ids_and_payloads'],'different')

    def test_actual_phase_four_disruption_and_debug_subject_controls(self):
        rules = ['SecRuleEngine On', 'SecResponseBodyAccess On',
                 'SecRule REQUEST_METHOD "@streq GET" "id:81,phase:1,pass,log,msg:\'pear\'"',
                 'SecRule REQUEST_METHOD "@streq GET" "id:82,phase:4,deny,status:409,msg:\'apple\'"']
        case = fixture(rules, expected={'http_code':409})
        case['response'] = {'headers': [['Content-Type', 'text/plain']], 'body': ['pear']}
        r = self.run_case(case)
        self.assertEqual(r['sides']['rust']['actual']['message_classifications'], ['0', '1'])
        self.assertEqual(r['comparison']['classified_retained_messages'], 'same', r)
        self.assertEqual(r['comparison']['ordinary_retained_message_phase_ids_and_payloads'], 'same')
        for side in ('native', 'rust'):
            actual = r['sides'][side]['actual']
            self.assertEqual(actual['http_code'], 409)
            self.assertTrue(actual['debug'])
            subject = actual['debug'].encode('utf-8', 'surrogateescape')
            pattern = subject.splitlines()[0]
            checks = paired.assertions({'debug_log': pattern.decode('utf-8', 'surrogateescape')}, actual, side, lambda p,s:p in s)
            self.assertEqual(checks['debug_log']['outcome'], 'passed')
            checks = paired.assertions({'debug_log':'ABSENT_LOCAL_CONTROL_93481'}, actual, side, lambda p,s:p in s)
            self.assertEqual(checks['debug_log']['outcome'], 'failed')
        self.assertEqual(r['sides']['native']['actual']['audit'], '')

    def test_public_redirect_metadata_retains_actual_unasserted_location(self):
        # Direct, fixed local control, not a relaxation of corpus admission.
        case = fixture(['SecRuleEngine On', 'SecResponseBodyAccess On',
                        'SecRule REQUEST_METHOD "@streq GET" "id:83,phase:4,redirect:/fruit/pear"'])
        case['response'] = {'headers': [['Content-Type', 'text/plain']], 'body':['pear']}
        case = paired.execute.prepared_case(record(case))
        native = subprocess.run([str(self.native)], input=paired.native_frame(case, 'control.json'),
                                text=True, capture_output=True, check=True)
        actuals = {'native': paired.native_observation(native.stdout)}
        rust = subprocess.run([str(BINARY), '--regression-observation-contract'],
                              input=paired.execute.bridge.frame(case)+'\n', text=True,
                              capture_output=True, check=True)
        status, observation, _, _, _ = rust.stdout.strip('\n').split('\t')
        self.assertEqual(status, 'observed', rust.stdout)
        actuals['rust'] = paired.execute.bridge.parse_observation(observation)
        actuals['rust'].update(http_code=302, debug='', error=None)
        self.assertEqual(paired.comparison(actuals['native'], actuals['rust'])['phase_interventions'], 'same')
        wrong = copy.deepcopy(actuals['rust'])
        wrong['stages'][3]['path_utf8_hex'] = b'/fruit/wrong'.hex()
        self.assertEqual(paired.comparison(actuals['native'], wrong)['phase_interventions'], 'different')
        for side, actual in actuals.items():
            for expected, supplemental in [('/fruit/pear', 'passed'), ('/wrong', 'failed')]:
                c = paired.assertions({'redirect_url':expected}, actual, side, lambda p,s:p in s)['redirect_url']
                self.assertEqual(c['outcome'], 'not_asserted')
                self.assertEqual(c['observed'], '/fruit/pear')
                self.assertEqual(c['supplemental_exact_outcome'], supplemental)

    def test_host_feedback_continues_after_early_intervention(self):
        r=self.run_case(fixture(['SecRuleEngine On','SecRule REQUEST_METHOD "@streq GET" "id:51,phase:1,deny,status:403"']))
        self.assertEqual(r['sides']['native']['actual']['http_code'],403)
        self.assertEqual(r['sides']['rust']['actual']['kind'],'rejection')
        self.assertEqual(len(r['sides']['rust']['actual']['stages']),5)
        self.assertNotIn('fault',r['sides']['rust'])
        self.assertEqual(r['comparison']['phase_interventions'],'same')

    def test_load_rejection_and_tool_fault_are_separate(self):
        r=self.run_case(fixture(['SecRuleEngine On','SecRule REQUEST_METHOD "@streq GET" "id:0"']))
        self.assertEqual(r['sides']['rust']['actual']['kind'],'load_rejection')
        self.assertNotIn('fault',r['sides']['rust'])
        r=paired.replay(record(fixture()),Path('/missing'),self.native,lambda p,s:p in s)
        self.assertEqual(r['sides']['rust']['fault'],'harness_fault')
        self.assertNotIn('comparison',r)
        r=self.run_case(fixture(),lambda p,s:(_ for _ in ()).throw(ValueError('invalid predicate')))
        self.assertEqual(r['sides']['native']['fault'],'harness_fault')

    def test_numeric_original_and_quoted_id_really_execute(self):
        root=Path('/opt/modsecurity-3.0.17/test/test-cases/regression')
        _, records=paired.adapt.stage(root/'variable-REQUEST_METHOD.json',root)
        self.assertEqual(records[0]['request_http_version_token'], '1.1')
        r=paired.replay(records[0],BINARY,self.native,lambda p,s:True)
        self.assertEqual(set(r['sides']), {'native','rust'})
        self.assertTrue(all('raw' in s for s in r['sides'].values()))
        r=self.run_case(fixture(['SecRuleEngine On',
            'SecRule REQUEST_METHOD "@streq GET" "id:\'71\',phase:1,pass,log,msg:\'pear\'"']))
        self.assertEqual(r['comparison']['ordinary_retained_message_phase_ids_and_payloads'], 'same')
        self.assertTrue(r['sides']['native']['actual']['messages'])

    def test_original_method_record_really_runs_both_apis(self):
        root=Path('/opt/modsecurity-3.0.17/test/test-cases/regression')
        _, records=paired.adapt.stage(root/'variable-REMOTE_ADDR.json',root)
        r=paired.replay(records[0],BINARY,self.native,ordinary_observations=True)
        self.assertEqual(set(r['sides']),{'native','rust'})
        self.assertTrue(all('raw' in s for s in r['sides'].values()))
        self.assertEqual(r['source_sha256'],paired.execute.digest(root/'variable-REMOTE_ADDR.json'))
        # Original, unchanged REG debug_log predicate is evaluated as part of
        # replay; independently discriminate its actual channel on each side.
        for side in ('native', 'rust'):
            actual = r['sides'][side]['actual']
            original = paired.assertions(records[0]['expected'], actual, side,
                                          paired.execute.matcher.pcre_search)
            # Preserve the unchanged original REG verdict. The Rust public
            # debug projection is known to miss this original message.
            self.assertEqual(original['debug_log']['outcome'],
                             'passed' if side == 'native' else 'failed',
                             (side, original['debug_log']))
            debug_actual = dict(actual)
            debug_actual.pop('ordinary_log_records', None)
            positive = paired.assertions({'debug_log': actual['debug'].splitlines()[0]}, debug_actual, side,
                                         lambda p,s:p in s)['debug_log']
            negative = paired.assertions({'debug_log': 'ABSENT_KAT_93481'}, debug_actual, side,
                                         lambda p,s:p in s)['debug_log']
            self.assertEqual((positive['outcome'], negative['outcome']),
                             ('passed', 'failed'), (side, positive, negative))

if __name__=='__main__':unittest.main()
