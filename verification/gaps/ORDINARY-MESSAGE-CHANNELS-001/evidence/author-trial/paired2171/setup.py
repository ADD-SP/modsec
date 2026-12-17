from pathlib import Path
p=Path('/tmp/paired2171')
flags=[('apple','log,auditlog'),('pear','log,noauditlog'),('plum','nolog,auditlog'),('peach','nolog,noauditlog'),('mango','log'),('guava','nolog')]
for engine in ['RelevantOnly','On','Off']:
 s=f'SecRuleEngine On\nSecAuditEngine {engine}\nSecAuditLogType Serial\nSecAuditLogFormat Native\nSecAuditLog /tmp/paired2171/sink.log\nSecAuditLogParts ABFHZ\n'
 for i,(fruit,flag) in enumerate(flags):
  for phase in [1,5]:
   s+=f'SecRule REQUEST_HEADERS:X-Harvest "@streq {fruit}" "id:{981000+i*10+phase},phase:{phase},pass,{flag},msg:\'fruit {fruit} p{phase}\',logdata:\'value=%{{TX.p{phase}}}\',setvar:TX.p{phase}=+1"\n'
 s+='SecRule REQUEST_METHOD "@streq PUT" "id:984901,phase:1,pass,log,noauditlog,msg:\'fruit lychee method\'"\n'
 (p/f'{engine}.conf').write_text(s)
(p/'inputs.tsv').write_text(''.join(f'{fruit}\tGET\t/basket/{fruit}\t{fruit}\n' for fruit,_ in flags)+'miss\tGET\t/basket/banana\tbanana\nput\tPUT\t/control\tlychee\nfresh\tGET\t/basket/apple\tapple\n')
# Preserve original pear complete physical rule file content; adapt only local sink and explicit Native format.
s=Path('/opt/tasks/T-2138/verification/evidence/T2138-late-relevant-selection/RelevantOnly.conf').read_text()
(p/'original-pear.conf').write_text(s.replace('/tmp/late2138/sink.log','/tmp/paired2171/sink.log'))
(p/'pear-inputs.tsv').write_text('pear-f\tGET\t/basket/pear\tpear\n')
