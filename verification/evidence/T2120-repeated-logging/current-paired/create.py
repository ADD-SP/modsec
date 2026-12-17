from pathlib import Path
p=Path('/tmp/logging2120')
(p/'inputs.tsv').write_text('fruit-a\tplum\nfruit-b\tfig\nfruit-c\tplum\nfruit-d\tfig\n')
for mode in ['Off','On','RelevantOnly']:
 (p/f'{mode}.conf').write_text(f'''SecRuleEngine On
SecAuditEngine {mode}
SecAuditLogType Serial
SecAuditLogParts AZ
SecAuditLog /tmp/logging2120/disposable-audit.log
SecAction "id:87300,phase:1,pass,nolog,setvar:tx.fruitcount=0"
SecRule REQUEST_METHOD "@streq GET" "id:87301,phase:1,pass,log,msg:'method witness'"
SecRule REQUEST_URI "@streq /fruit/plum" "id:87302,phase:1,pass,log,msg:'uri witness'"
SecRule REQUEST_HEADERS:X-Fruit "@streq plum" "id:87303,phase:5,pass,log,msg:'plum occurrence',setvar:tx.fruitcount=+1"
SecRule TX:fruitcount "@ge 0" "id:87304,phase:5,pass,log,msg:'counter %{{TX.fruitcount}}',logdata:'fruit %{{TX.fruitcount}}'"
SecRule TX:fruitcount "@eq 2" "id:87305,phase:5,pass,log,msg:'second occurrence witness'"
''')
