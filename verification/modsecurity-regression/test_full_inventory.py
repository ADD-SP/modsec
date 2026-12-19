"""Known answers for complete-mode policy, isolation, and actual channels."""
import copy
import errno
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
import adapt
import full_inventory
import paired
from test_execute import BINARY, ROOT, fixture, record


class CompletePolicyTests(unittest.TestCase):
    def test_bounded_selections_reject_mixed_modes_before_execution(self):
        import itertools
        modes = ('--ordinary-audit', '--ordinary-server-logs', '--benign-incomplete')
        with tempfile.TemporaryDirectory() as tmp:
            for left, right in itertools.combinations(modes, 2):
                output = Path(tmp) / 'must-not-exist'
                child = subprocess.run(
                    ['python3', str(Path(paired.__file__)), str(Path(tmp)),
                     '--rust', str(BINARY), '--output', str(output), left, right],
                    capture_output=True, text=True)
                self.assertEqual(child.returncode, 2, child.stderr)
                self.assertIn('bounded selections are exclusive', child.stderr)
                self.assertFalse(output.exists())

    def test_version_metadata_is_not_a_reg_execution_gate(self):
        # regression_test.cc parses these; regression.cc never consults them.
        case = fixture()
        case.update(version_min=209000, version_max=-1, resource='libxml2')
        before = copy.deepcopy(case)
        self.assertIsNone(full_inventory.eligibility(case))
        self.assertEqual(case, before)

    def test_network_resources_not_faked_or_replaced(self):
        for rules in [['SecRemoteRules key https://example.invalid/rules'],
                      ['SecRule REMOTE_ADDR "@ipMatchFromFile https://example.invalid/list" "id:1"']]:
            case = fixture(rules)
            self.assertEqual(full_inventory.eligibility(case), 'external_resource_requires_forbidden_traffic')
        self.assertIsNone(full_inventory.eligibility(fixture(['SecRule ARGS "@rx pear" "id:1,redirect:https://example.invalid/pear"'])))

    def test_reg_predicate_defaults_not_ut_defaults(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = Path(tmp)/'pcre'
            flags = subprocess.check_output(['pkg-config','--cflags','--libs','libpcre2-8'],text=True).split()
            subprocess.run(['g++','-std=c++17','-DMODSECURITY_REG_PREDICATES',str(paired.execute.matcher.PCRE_HELPER),*flags,'-o',str(binary)],check=True)
            for pattern, subject in [(b'a.*b', b'a\nb'), (b'^b$', b'a\nb\nc')]:
                child = subprocess.run([str(binary)],input=pattern.hex()+'\n'+subject.hex()+'\n',text=True)
                self.assertEqual(child.returncode, 0)
            child = subprocess.run([str(binary)],input=b'a.*z'.hex()+'\n'+b'a\nb'.hex()+'\n',text=True)
            self.assertEqual(child.returncode, 1)

    def test_original_inventory_and_resources_are_archive_bound(self):
        original = Path('/opt/modsecurity-3.0.17/test/test-cases/regression')
        self.assertGreater(len(full_inventory.verify_originals(original)), 198)
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, 'changed.json').write_text('[]')
            with self.assertRaisesRegex(ValueError, 'exact original'):
                full_inventory.verify_originals(Path(tmp))


class IsolatedActualTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.output = Path(cls.tmp.name)
        cls.control = cls.output/'control'
        source = cls.output/'control.cpp'
        source.write_text('''#include <sys/socket.h>
#include <cerrno>
#include <cstdio>
#include <unistd.h>
int main() {
 int s=socket(AF_INET,SOCK_STREAM,0); int e=errno;
 FILE *f=fopen("/tmp/control", "w"); if(!f) return 3; fputs("pear",f); fclose(f);
 printf("%d %d %d %d\\n",s,e,(int)getuid(),access("/workspace",F_OK)); return 0;
}''')
        subprocess.run(['g++','-std=c++17','-Wall','-Wextra','-Werror',str(source),'-o',str(cls.control)],check=True)
        cls.native = cls.output/'native'
        flags=subprocess.check_output(['pkg-config','--cflags','--libs','modsecurity'],text=True).split()
        subprocess.run(['g++','-std=c++17','-Wall','-Wextra','-Werror',str(Path(paired.__file__).with_name('native.cpp')),*flags,'-o',str(cls.native)],check=True)
        subprocess.run(['cargo','build','-p','modsec-reference-regression-replay','--locked'],cwd=ROOT,check=True,capture_output=True)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    @staticmethod
    def umask():
        import os
        mode = os.umask(0)
        os.umask(mode)
        return mode

    def test_sockets_denied_unprivileged_no_workspace_and_effects_retained(self):
        runner=full_inventory.IsolatedRunner(self.output,[self.control])
        try:
            for side in ('native','rust'):
                child=runner.run('control#1',side,[str(self.control)],capture_output=True,text=True,check=True)
                self.assertEqual(child.stdout, f'-1 {errno.EPERM} 65534 -1\n')
                effect=json.loads((self.output/'effects/control#1'/f'{side}.json').read_text())
                self.assertEqual(effect,[dict(path='/tmp/control',mode=oct(0o666 & ~self.umask()),bytes_hex=b'pear'.hex())])
            self.assertTrue(runner.capabilities['libxml2'])
        finally:
            runner.close()

    def test_named_timezone_present_and_missing_are_distinct_real_results(self):
        runner = full_inventory.IsolatedRunner(self.output, [BINARY.resolve(), self.native])
        try:
            case = fixture(['SecRuleEngine On',
                            'SecRule TIME_HOUR "@contains test" "id:856,phase:3,pass"'])
            original = record(case)
            good = paired.replay(original, BINARY.resolve(), self.native, pcre=lambda p,s:p in s, full=runner)
            self.assertEqual(good['sides']['rust']['actual']['kind'], 'acceptance')
            utc = runner.template / 'usr/share/zoneinfo/UTC'
            self.assertEqual(full_inventory.digest(utc.read_bytes()),
                             runner.environment_files['/usr/share/zoneinfo/UTC']['sha256'])
            utc.unlink()
            bad = paired.replay(original, BINARY.resolve(), self.native, pcre=lambda p,s:p in s, full=runner)
            actual = bad['sides']['rust']['actual']
            self.assertEqual(actual['kind'], 'stage_execution_error')
            self.assertEqual(actual['error_observation']['type'], 'TransactionError::VariableResolution')
            self.assertIn('InvalidTimeZone("UTC")', actual['error_observation']['debug'])
            self.assertEqual(bad['comparison']['rust_execution_evidence']['termination'], 'typed_engine_error_observed')
            self.assertEqual(bad['sides']['rust']['checks']['http_code']['outcome'], 'held')
        finally:
            runner.close()

    def test_full_mode_resolves_relative_executables_to_isolated_runner_identity(self):
        # Full mode maps the host executable identity to a jailed /clients/N
        # path. Passing relative caller paths must still select those exact
        # registered binaries after paired.replay normalizes them.
        runner = full_inventory.IsolatedRunner(self.output, [BINARY.resolve(), self.native])
        try:
            case = fixture(['SecRuleEngine On',
                            'SecRule REQUEST_METHOD "@streq GET" "id:855,phase:1,pass"'])
            rust_relative = Path(os.path.relpath(BINARY, Path.cwd()))
            native_relative = Path(os.path.relpath(self.native, Path.cwd()))
            result = paired.replay(record(case), rust_relative, native_relative,
                                   pcre=lambda p, s: p in s, full=runner)
            self.assertNotIn('fault', result, result)
            self.assertEqual([entry['command'][0] for entry in runner.commands],
                             ['/clients/1', '/clients/0'], result)
            # This case isolates executable identity, not host-body equivalence:
            # the omitted optional body representation differs across adapters.
            for side in ('native', 'rust'):
                self.assertEqual(result['sides'][side]['checks']['http_code']['outcome'], 'passed')
                self.assertIn(result['sides'][side]['actual']['kind'], ('execution', 'acceptance'))
        finally:
            runner.close()

    def test_public_retained_metadata_projection_and_negative_control(self):
        runner = full_inventory.IsolatedRunner(self.output, [BINARY.resolve(), self.native])
        try:
            case = fixture(['SecRuleEngine On',
                            "SecRule REQUEST_METHOD \"@streq GET\" \"id:856,phase:1,pass,log,msg:'pear',ver:'fruit',rev:'2',severity:'NOTICE',accuracy:'3',maturity:'4'\""])
            result = paired.replay(record(case), BINARY.resolve(), self.native, pcre=lambda p,s:p in s, full=runner)
            native = result['sides']['native']['actual']
            rust = result['sides']['rust']['actual']
            rows = [f for f in native['public_host_observations'] if f[:2] == ['message_metadata', 'logging']]
            self.assertEqual(rows, [['message_metadata', 'logging', '856', '5', b'fruit'.hex(), b'2'.hex(), '3', '4']])
            self.assertEqual(result['comparison']['public_host_channels']['message_metadata']['logging'], 'same')
            mutated = copy.deepcopy(rust)
            for row in mutated['public_host_observations']:
                if row[:2] == ['message_metadata', 'logging']:
                    row[3] = '4'
            self.assertEqual(paired.compare_host_channels(native, mutated)['message_metadata']['logging'], 'different')
        finally:
            runner.close()

    def test_ordinary_server_text_actual_pair_and_negative_controls(self):
        import re
        runner = full_inventory.IsolatedRunner(self.output, [BINARY.resolve(), self.native])
        try:
            for rule in (
                'SecRule REQUEST_METHOD "@unconditionalMatch" "id:8739,phase:1,pass,log,msg:\'pear\'"',
                'SecRule REQUEST_METHOD "@streq GET" "id:8735,phase:1,pass,log,msg:\'pear\',logdata:\'apple\',tag:\'fruit\'"',
                'SecAction "id:8736,phase:1,pass,log,msg:\'pear\'"',
                'SecRule ARGS_GET:fruit "@contains pear" "id:8737,phase:1,pass,log,msg:\'pear\'"',
            ):
                case = fixture(['SecRuleEngine On', rule], expected={'error_log': '[msg "pear"]'})
                case['request']['uri'] = '/basket?fruit=ripepear'
                original = record(case); before = copy.deepcopy(original)
                result = paired.replay(original, BINARY.resolve(), self.native, pcre=lambda p,s:p in s, full=runner)
                self.assertEqual(original, before)
                subjects = []
                for side in ('native', 'rust'):
                    entry = result['sides'][side]
                    self.assertNotIn('fault', entry, entry)
                    self.assertEqual(entry['checks']['error_log']['outcome'], 'passed', entry)
                    subject = entry['actual']['error']
                    self.assertTrue(subject.startswith('ModSecurity: Warning. '), subject)
                    self.assertIn('[file "control.json"] [line "2"]', subject)
                    subjects.append(re.sub(r'\[unique_id "[^"\n]*"\]', '[unique_id "NORMALIZED"]', subject))
                    negative = paired.assertions({'error_log': 'ABSENT_GARDEN_CONTROL'}, entry['actual'], side, lambda p,s:p in s)
                    self.assertEqual(negative['error_log']['outcome'], 'failed')
                self.assertEqual(subjects[0], subjects[1])
            for action in ('pass', 'deny,status:403'):
                case = fixture(['SecRuleEngine On', f'SecRule REQUEST_METHOD "@rx GET" "id:8738,phase:1,{action},log,msg:\'pear\'"'], expected={'error_log': 'pear'})
                result = paired.replay(record(case), BINARY.resolve(), self.native, pcre=lambda p,s:p in s, full=runner)
                self.assertEqual(result['sides']['native']['checks']['error_log']['outcome'], 'passed')
                self.assertIsNone(result['sides']['rust']['actual']['error'])
                rust_check = result['sides']['rust']['checks']['error_log']
                # The structured field channel is available even where no rendered
                # server-error string exists; a captured empty record list is a
                # negative actual, not an unavailable observation.
                self.assertEqual(rust_check['outcome'],
                                 'passed' if action == 'pass' else 'failed', rust_check)
                self.assertEqual(rust_check['ordinary_record_predicate']['matched'],
                                 action == 'pass')
                self.assertFalse(rust_check['ordinary_record_predicate']['compatibility_claim'])
        finally:
            runner.close()

    def test_configured_audit_captures_actual_file_and_not_serializer_context(self):
        runner=full_inventory.IsolatedRunner(self.output,[BINARY.resolve(),self.native])
        runner.configured_audit = True
        try:
            case=fixture(['SecRuleEngine On', 'SecAuditEngine On', 'SecAuditLog /tmp/actual-audit',
                          'SecAuditLogParts AZ', 'SecAction "id:92,phase:1,pass"'])
            case['client']={'ip':'192.0.2.1','port':1234}
            case['server']={'ip':'192.0.2.2','port':80}
            case['expected']={'audit_log':'-Z--'}
            result=paired.replay(record(case),BINARY.resolve(),self.native,pcre=lambda p,s:p in s,full=runner)
            for side in ('native', 'rust'):
                self.assertNotIn('fault', result['sides'][side], result)
                self.assertEqual(result['sides'][side]['checks']['audit_log']['outcome'], 'passed')
            actual=result['sides']['rust']['actual']
            self.assertTrue(actual['audit_capture']['file_present'])
            self.assertNotIn('regboundary', actual['audit'])
            self.assertIn('regboundary', actual['audit_serializer_candidate'])
            effects=json.loads((self.output/'effects/control.json#1/rust.json').read_text())
            output=next(e for e in effects if e['path']=='/tmp/actual-audit')
            self.assertEqual(output['bytes_hex'], actual['audit_capture']['bytes_hex'])
        finally:
            runner.close()

    def test_actual_bodies_headers_audit_and_wrong_status_not_fabricated(self):
        runner=full_inventory.IsolatedRunner(self.output,[BINARY.resolve(),self.native])
        try:
            case=fixture(['SecRuleEngine On', 'SecAuditEngine On', 'SecAuditLog /tmp/actual-audit',
                          'SecAuditLogParts AZ', 'SecAction "id:91,phase:1,pass"'])
            case['client']={'ip':'192.0.2.1','port':1234}
            case['server']={'ip':'192.0.2.2','port':80}
            case['request']['body']=['pear']
            case['request']['headers']=[['Fruit','pear'],['Fruit','plum']]
            case['expected']={'http_code':418, 'audit_log':'-Z--'}
            original=record(case); before=copy.deepcopy(original)
            result=paired.replay(original,BINARY.resolve(),self.native,pcre=lambda p,s:p in s,full=runner)
            self.assertEqual(original,before)
            for side in ('native','rust'):
                data=result['sides'][side]
                self.assertNotIn('fault',data,data)
                self.assertEqual(data['checks']['http_code']['outcome'],'failed')
                self.assertEqual(data['checks']['audit_log']['outcome'],'passed')
                actual=data['actual']
                self.assertIn('-Z--',actual['audit'])
                observed=actual['public_host_observations']
                self.assertIn(['host_body','request_body','request',b'pear'.hex()], observed)
                self.assertIn(['host_header','request_headers','request',b'Fruit'.hex(),b'plum'.hex()], observed)
            self.assertTrue(json.loads((self.output/'effects/control.json#1/native.json').read_text()))
        finally:
            runner.close()


class HostComparisonTests(unittest.TestCase):
    def test_body_header_mismatch_absence_and_duplicate_multiplicity(self):
        from observations import compare_host_channels
        frames = [['host_body','request_body','request','70656172'],
                  ['host_header','request_body','request','58','61'],
                  ['host_header','request_body','request','58','62']]
        native = dict(public_host_observations=copy.deepcopy(frames), audit='')
        rust = dict(public_host_observations=list(reversed(copy.deepcopy(frames))), audit='')
        result = compare_host_channels(native, rust)
        self.assertEqual(result['body_headers']['request_body']['request'],dict(body='same',headers='same'))
        self.assertEqual(result['body_headers']['logging']['request']['body'],'held')
        self.assertEqual(result['audit']['outcome'],'held')
        rust['public_host_observations'][0][3] = '63'
        self.assertEqual(compare_host_channels(native,rust)['body_headers']['request_body']['request']['headers'],'different')
        rust['public_host_observations'][-1][3] = '-'
        self.assertEqual(compare_host_channels(native,rust)['body_headers']['request_body']['request']['body'],'different')
