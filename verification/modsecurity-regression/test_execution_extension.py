"""Admission and exact-source controls for the sequential offline host extension."""
import copy
import unittest
import paired
from test_execute import fixture, record


class OrdinaryAdmissionTests(unittest.TestCase):
    def test_updates_use_same_bounded_actions_and_original_source(self):
        for directive in [
            'SecRuleUpdateActionById 81 "pass,log,msg:\'pear\'"',
            'SecRuleUpdateTargetById 81 "!ARGS:/fruit$/"',
            'SecRuleUpdateTargetByMsg fruit !ARGS:pear',
            'SecRuleUpdateTargetByTag fruit !ARGS',
            'SecComponentSignature "fruit/1.2"',
            'SecWebAppId fruit',
            'SecRequestBodyNoFilesLimit 20',
            'SecArgumentsLimit 5',
            'SecRequestBodyJsonDepthLimit 5',
        ]:
            case = fixture(['SecRuleEngine On', directive])
            self.assertIsNone(paired.eligibility(case), directive)
            original = record(case)
            before = copy.deepcopy(original)
            prepared = paired.execute.prepared_case(original)
            native = paired.native_frame(prepared)
            rust = paired.execute.bridge.frame(prepared)
            self.assertIn(paired.execute.bridge.hx(directive), native)
            self.assertIn(paired.execute.bridge.hx(directive), rust)
            self.assertEqual(original, before)

    def test_new_body_processors_are_memory_only(self):
        for processor in ('JSON', 'URLENCODED'):
            case = fixture([f'SecAction "id:81,phase:1,pass,ctl:requestBodyProcessor={processor}"'])
            self.assertIsNone(paired.eligibility(case))
        for processor in ('XML', 'MULTIPART', 'local'):
            case = fixture([f'SecAction "id:81,phase:1,pass,ctl:requestBodyProcessor={processor}"'])
            self.assertIsNotNone(paired.eligibility(case))

    def test_new_update_grammar_never_admits_effectful_actions_or_variables(self):
        for directive in [
            'SecRuleUpdateActionById 81 "exec:local"',
            'SecRuleUpdateActionById 81 "initcol:ip=fruit"',
            'SecRuleUpdateActionById 81 "ctl:auditLogParts=+A"',
            'SecRuleUpdateActionById 81 "setenv:FRUIT=pear"',
            'SecRuleUpdateActionById 81 "setvar:ip.fruit=pear"',
            'SecRuleUpdateTargetById 81 IP:fruit',
            'SecWebAppId fruit\nInclude local.conf',
            'SecComponentSignature "fruit" Include local.conf',
            'SecAction "id:81,redirect:\'http://%{ENV.FRUIT}/\'"',
        ]:
            self.assertIsNotNone(paired.eligibility(fixture([directive])), directive)

    def test_redirect_only_returns_host_data_never_fetches_url(self):
        self.assertIsNone(paired.eligibility(fixture(['SecAction "id:81,phase:1,redirect:\'https://fruit.invalid/%{REQUEST_URI}\'"'])))
        self.assertIsNone(paired.eligibility(fixture(['SecAction "id:81,phase:1,drop"'])))


if __name__ == '__main__':
    unittest.main()
