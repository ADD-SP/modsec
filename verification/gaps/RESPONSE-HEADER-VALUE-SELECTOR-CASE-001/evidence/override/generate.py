from pathlib import Path
p=Path(__file__).parent
selectors=[('literal-upper','X-Basket'),('literal-lower','x-basket'),('implicit-upper','/^X-Basket$/'),('implicit-lower','/^x-basket$/'),('explicit-i','/(?i)^X-Basket$/'),('override-upper','/(?-i)^X-Basket$/'),('override-lower','/(?-i)^x-basket$/')]
rules=['SecRuleEngine On']
index=['id\tphase\tselector\tvariable\toperator']
i=975000
for phase in [1,3]:
 for label,sel in selectors:
  for var,op in [('RESPONSE_HEADERS','@streq apple'),('RESPONSE_HEADERS','@streq pear'),('&RESPONSE_HEADERS','@eq 0'),('&RESPONSE_HEADERS','@eq 1'),('&RESPONSE_HEADERS','@eq 2')]:
   i+=1
   msg=f'{label}:{var}:{op}:phase{phase}'
   rules.append(f'SecRule {var}:{sel} "{op}" "id:{i},phase:{phase},pass,log,msg:\'{msg}\',logdata:\'fruit-label\'"')
   index.append(f'{i}\t{phase}\t{sel}\t{var}\t{op}')
(p/'rules.conf').write_text('\n'.join(rules)+'\n')
(p/'rule-index.tsv').write_text('\n'.join(index)+'\n')
cases=[('upper','X-Basket=apple'),('lower','x-basket=apple'),('mixed','X-Basket=apple;x-basket=pear'),('repeat-upper','X-Basket=apple;X-Basket=pear'),('repeat-lower','x-basket=apple;x-basket=pear'),('near','X-Baskets=apple'),('absent','X-Other=pear'),('empty','X-Basket='),('fresh-upper','X-Basket=apple')]
(p/'inputs.tsv').write_text(''.join(f'{name}-{when}\t{when}\t{headers}\n' for when in ['early','delayed'] for name,headers in cases))
