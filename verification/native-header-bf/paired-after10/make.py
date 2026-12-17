from pathlib import Path
p=Path('/tmp/t2157-paired'); (p/'inputs').mkdir(exist_ok=True); (p/'raw').mkdir(exist_ok=True)
(p/'inputs/transactions.tsv').write_text('apple\tGET\t/fruit/apple?kind=pear\t1.1\t200\tHTTP/1.1\tordered\npear\tGET\t/fruit/apple?kind=pear\t1.1\t200\tHTTP/1.1\tempty\nplum\tGET\t/fruit/apple?kind=pear\t1.1\t200\tHTTP/1.1\tmissing\npeach\tPOST\t/fruit/peach\t1.0\t201\tHTTP/1.0\tchanged\napple-fresh\tGET\t/fruit/apple?kind=pear\t1.1\t200\tHTTP/1.1\tordered\n')
for parts in ['ABZ','AFZ','ABFZ','AZ']:
 (p/f'inputs/{parts}.conf').write_text(f'SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Serial\nSecAuditLogFormat Native\nSecAuditLogParts {parts}\nSecAuditLog /tmp/t2157-paired/raw/native-{parts}.audit\nSecRule REQUEST_METHOD "@streq GET" "id:731401,phase:1,pass,log,msg:\'X-Fruit apple\'"\nSecRule REQUEST_METHOD "@streq POST" "id:731402,phase:1,pass,log,msg:\'X-Fruit peach\'"\n')
