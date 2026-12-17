from pathlib import Path
p=Path('/tmp/headerpairs2144'); (p/'fixtures').mkdir(exist_ok=True)
(p/'inputs.tsv').write_text('quince-P.81\tPROPFIND\t/orchard/quince?bin=12\tquince\nquince-F.84\tPROPFIND\t/orchard/quince?bin=12\tquince\ndamson-N.82\tPROPFIND\t/orchard/quince?bin=12\tdamson\nloquat-L.83\tPROPFIND\t/orchard/loquat?bin=13\tloquat\n')
base='SecRuleEngine On\nSecAuditEngine Off\n'
quince='SecRule REQUEST_HEADERS:X-Fruit "@streq quince" "id:96431,phase:1,pass,log,msg:\'fruit quince headers\'"\nSecRule REQUEST_HEADERS:X-Fruit "@streq quince" "id:96432,phase:5,pass,log,msg:\'fruit quince logging\'"\n'
loquat='SecRule REQUEST_HEADERS:X-Fruit "@streq loquat" "id:96435,phase:1,pass,log,msg:\'fruit loquat headers\'"\n'
(p/'fixtures/public.conf').write_text(base+quince+loquat)
counter='SecRule REQUEST_HEADERS:X-Fruit "@streq quince" "id:96501,phase:1,pass,log,msg:\'fruit quince count\',setvar:TX.counter=+1,logdata:\'count=%{TX.counter}\',tag:\'fruit\',ver:\'fruit-v1\',rev:\'2\'"\nSecRule REQUEST_HEADERS:X-Fruit "@streq quince" "id:96502,phase:5,pass,log,msg:\'fruit quince logging count\',logdata:\'count=%{TX.counter}\'"\n'
(p/'fixtures/counter.conf').write_text(base+counter)
# URI/method witnesses are positive only on the intended orchard input.
(p/'fixtures/known.conf').write_text(base+quince+loquat+'SecRule REQUEST_METHOD "@streq PROPFIND" "id:96433,phase:1,pass,log,msg:\'fruit method\'"\nSecRule REQUEST_URI "@streq /orchard/quince?bin=12" "id:96434,phase:1,pass,log,msg:\'fruit uri\'"\n')
