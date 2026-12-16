from pathlib import Path
p=Path(__file__).parent/'fixtures'
macros={'original':'%{RULE:unknown}', 'unknown':'%{RULE:guava}', 'case':'%{rUlE:GuAvA}', 'upper':'%{RULE:UNKNOWN}', 'dot':'%{RULE.guava}', 'colon':'%{RULE:guava:plum}', 'empty':'%{RULE:}', 'empty_dot':'%{RULE.}', 'omitted':'%{RULE}', 'msg':'%{RULE:msg}', 'rev':'%{RULE:rev}', 'method':'%{REQUEST_METHOD}', 'wrong_family':'%{ORCHARD:guava}', 'wrong_context':'%{REQUEST_BASENMAE}', 'empty_macro':'%{}', 'unclosed_unknown':'%{RULE:guava', 'unclosed_empty':'%{RULE:', 'unclosed_omitted':'%{RULE', 'unclosed_method':'%{REQUEST_METHOD', 'unclosed_wrong':'%{ORCHARD:guava', 'literal':'guava'}
for kind in ['rule','action']:
 for name,macro in macros.items():
  prefix='SecRule REQUEST_METHOD "@streq PATCH" ' if kind=='rule' else 'SecAction '
  # Original exact self= text separate; variants use both prefix and suffix.
  value='self='+macro if name=='original' else 'before='+macro+'/after'
  source='SecRuleEngine On\n'+prefix+'"id:976001,phase:1,pass,log,rev:7,msg:\'apricot\',logdata:\''+value+'\'"\n'
  source+='SecAction "id:976002,phase:1,pass,log,msg:\'tail\',logdata:\'plum\'"\n'
  (p/f'{kind}-{name}.conf').write_text(source)
# Deliberate assignment boundary: expansion here is NOT retained logdata.
for kind in ['rule','action']:
 prefix='SecRule REQUEST_METHOD "@streq PATCH" ' if kind=='rule' else 'SecAction '
 source='SecRuleEngine On\n'+prefix+'"id:976001,phase:1,pass,log,msg:\'apricot\',setvar:\'tx.fruit=%{RULE:guava}\',logdata:\'assigned=%{TX.fruit}\'"\nSecAction "id:976002,phase:1,pass,log,msg:\'tail\',logdata:\'plum\'"\n'
 (p/f'{kind}-assignment.conf').write_text(source)

for kind in ['rule','action']:
 source=(p/f'{kind}-assignment.conf').read_text().replace("tx.fruit=%{RULE:guava}","tx.fruit=before=%{RULE:guava}/after")
 (p/f'{kind}-assignment_extra_equals.conf').write_text(source)
