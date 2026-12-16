from pathlib import Path
p=Path(__file__).parent
f=p/'fixtures'
(f/'01-absent-update.conf').write_text("""SecRuleEngine On
SecAction "id:89440,phase:1,pass,log"
SecRuleUpdateActionById 89440 "msg:'quince-late'"
""")
(f/'02-declared-copy.conf').write_text("""SecRuleEngine On
SecAction "id:89441,phase:1,pass,log,msg:'quince-solid',setvar:tx.picked=%{RULE:msg},logdata:'kept=[%{TX:picked}]'"
SecRule &TX:picked "@eq 1" "id:89442,phase:1,pass,log,msg:'picked-present',logdata:'picked=[%{TX:picked}]'"
SecRule TX:picked "@rx ^$" "id:89443,phase:1,pass,log,msg:'picked-empty'"
""")
(f/'03-present-empty.conf').write_text("""SecRuleEngine On
SecAction "id:89420,phase:1,pass,nolog,setvar:tx.empty=%{RULE:msg},setvar:tx.fruit=quince"
SecAction "id:89444,phase:1,pass,log,msg:'%{TX:empty}',logdata:'quince-empty'"
""")
# Retain minima unchanged; variants only vary literal declaration, updates and log.
for name, declaration, logging, updates in [
 ('04-absent', '', 'log', []),
 ('05-explicit-empty', ",msg:''", 'log', []),
 ('06-declared-updates', ",msg:'quince-solid'", 'log', ['quince-first','quince-last']),
 ('07-declared-updates-nolog', ",msg:'quince-solid'", 'nolog', ['quince-first','quince-last']),
 ('08-absent-updates', '', 'log', ['quince-first','quince-last']),
 ('09-empty-updates', ",msg:''", 'log', ['quince-first','quince-last']),
 ('10-declared-nolog', ",msg:'quince-solid'", 'nolog', []),
]:
 s='SecRuleEngine On\n'
 s+=f'SecAction "id:89500,phase:1,pass,{logging}{declaration},setvar:tx.picked=%{{RULE:msg}},logdata:\'kept=[%{{TX:picked}}]\'"\n'
 for value in updates:
  s+=f'SecRuleUpdateActionById 89500 "msg:\'{value}\'"\n'
 s+='SecRule &TX:picked "@eq 1" "id:89501,phase:1,pass,log,msg:\'picked-present\',logdata:\'picked=[%{TX:picked}]\'"\n'
 s+='SecRule TX:picked "@rx ^$" "id:89502,phase:1,pass,log,msg:\'picked-empty\'"\n'
 (f/(name+'.conf')).write_text(s)
(f/'11-empty-witness.conf').write_text((f/'03-present-empty.conf').read_text()+"""SecRule &TX:empty "@eq 1" "id:89445,phase:1,pass,log,msg:'seed-present'"
SecRule TX:empty "@rx ^$" "id:89446,phase:1,pass,log,msg:'seed-empty'"
SecRule TX:fruit "@streq quince" "id:89447,phase:1,pass,log,msg:'fruit-control'"
""")
(f/'12-rule-control.conf').write_text("""SecRuleEngine On
SecRule REQUEST_METHOD "@rx ." "id:89600,phase:1,pass,log,msg:'quince-solid',setvar:tx.picked=%{RULE:msg},logdata:'kept=[%{TX:picked}]'"
SecRuleUpdateActionById 89600 "msg:'quince-first'"
SecRuleUpdateActionById 89600 "msg:'quince-last'"
SecRule &TX:picked "@eq 1" "id:89601,phase:1,pass,log,msg:'picked-present',logdata:'picked=[%{TX:picked}]'"
SecRule TX:picked "@rx ^$" "id:89602,phase:1,pass,log,msg:'picked-empty'"
""")
(f/'13-invalid-phase.conf').write_text('SecRuleEngine On\nSecAction "id:89700,phase:quince,pass,log,msg:\'quince-error\'"\n')
(p/'transactions.tsv').write_text('GET\t/quince\t1.1\nPOST\t/quince\t1.1\nPATCH\t/quince\t1.1\nGET\t/quince\t1.1\n')
