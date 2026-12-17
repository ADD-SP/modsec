from pathlib import Path
p=Path(__file__).resolve().parent
rules='''SecRuleEngine On
SecAuditLogType Serial
SecAuditLog /tmp/late2138/sink.log
SecAuditLogParts ABFHZ
SecRule REQUEST_HEADERS:X-Harvest "@streq quince" "id:96303,phase:5,pass,nolog,setvar:TX.count=+1"
SecRule TX:count "@ge 2" "id:96304,phase:5,pass,log,msg:'fruit quince first',logdata:'count=%{TX.count}'"
SecRule TX:count "@ge 2" "id:96305,phase:5,pass,log,msg:'fruit quince second',logdata:'count=%{TX.count}'"
SecRule REQUEST_HEADERS:X-Harvest "@streq guava" "id:96401,phase:5,pass,log,msg:'fruit guava',setvar:TX.guava=+1,logdata:'count=%{TX.guava}'"
SecRule REQUEST_HEADERS:X-Harvest "@streq peach" "id:96402,phase:5,pass,nolog,setvar:TX.peach=+1"
SecRule TX:peach "@ge 3" "id:96403,phase:5,pass,log,msg:'fruit peach',logdata:'count=%{TX.peach}'"
SecRule REQUEST_HEADERS:X-Harvest "@streq pear" "id:96404,phase:5,pass,log,noauditlog,msg:'fruit pear'"
SecRule REQUEST_HEADERS:X-Harvest "@streq mango" "id:96405,phase:5,pass,log,auditlog,msg:'fruit mango'"
'''
for mode in ['Off','On','RelevantOnly','Absent']:
 (p/(mode+'.conf')).write_text(('' if mode=='Absent' else 'SecAuditEngine '+mode+'\n')+rules)
(p/'inputs.tsv').write_text('quince-a\tPATCH\t/crate/quince?tray=4\tquince\nmiss-b\tPATCH\t/crate/quince?tray=4\trambutan\nguava-c\tOPTIONS\t/crate/fruit?tray=4\tguava\nquince-d\tPATCH\t/crate/quince?tray=4\tquince\npeach-e\tGET\t/basket/peach\tpeach\npear-f\tGET\t/basket/pear\tpear\nmango-g\tGET\t/basket/mango\tmango\nabsent-h\tGET\t/basket/fruit\t-\n')
