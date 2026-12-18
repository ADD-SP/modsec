"""Known answers for complete-mode policy, isolation, and actual channels."""
import copy
import errno
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
import adapt
import full_inventory
import paired
from test_execute import BINARY, ROOT, fixture, record


class CompletePolicyTests(unittest.TestCase):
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
