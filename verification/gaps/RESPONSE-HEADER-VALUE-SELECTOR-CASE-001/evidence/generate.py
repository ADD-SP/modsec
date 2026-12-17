from pathlib import Path
p=Path(__file__).parent
rows=[('upper','X-Basket=apple'),('lower','x-basket=apple'),('repeat-upper','X-Basket=apple;X-Basket=pear'),('mixed','X-Basket=apple;x-basket=pear'),('near','X-Baskets=plum'),('absent','X-Other=plum'),('empty','X-Basket='),('repeat-lower','x-basket=pear;x-basket=apple'),('fresh-upper','X-Basket=apple')]
(p/'inputs.tsv').write_text(''.join(f'{label}-{timing}\t{timing}\t{headers}\n' for timing in ['early','delayed'] for label,headers in rows))
sels=[('original','/^X-Basket$/'),('lower','/^x-basket$/'),('insensitive','/(?i)^x-basket$/'),('near','/^X-Baskets$/'),('literal-upper','X-Basket'),('literal-lower','x-basket')]
rules=['SecRuleEngine On']
rules += ['SecRule REQUEST_METHOD "@streq GET" "id:709998,phase:1,pass,log,msg:\'method-GET\',logdata:\'GET\'"', 'SecRule REQUEST_URI "@streq /fruit" "id:709999,phase:1,pass,log,msg:\'uri-fruit\',logdata:\'/fruit\'"']
index=['id\tphase\tvariable\toperator']
i=710000
for phase in [1,3]:
 for label,sel in sels:
  for var,ops in [(f'RESPONSE_HEADERS:{sel}',['@streq apple','@streq pear','@streq plum','@rx ^$']),(f'&RESPONSE_HEADERS:{sel}',['@eq 0','@eq 1','@eq 2','@eq 3']),(f'&RESPONSE_HEADERS_NAMES:{sel}',['@eq 0','@eq 1','@eq 2','@eq 3'])]:
   for op in ops:
    i+=1
    rules.append(f'SecRule {var} "{op}" "id:{i},phase:{phase},pass,log,msg:\'fruit-{i}\',logdata:\'label-{i}\'"')
    index.append(f'{i}\t{phase}\t{var}\t{op}')
(p/'rules.conf').write_text('\n'.join(rules)+'\n')
(p/'rule-index.tsv').write_text('\n'.join(index)+'\n')
