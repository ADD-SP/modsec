from pathlib import Path
p=Path('/tmp/namecounts')
(p/'inputs.tsv').write_text('query\t/fruit?apple=pear&plum=peach\t\nform\t/fruit\tapple=pear&plum=peach\nboth\t/fruit?apple=pear&plum=peach\tapple=pear&plum=peach\nrepeated\t/fruit?apple=pear&apple=plum&peach=pear\tapple=pear&apple=plum&peach=pear\nempty\t/fruit\t\n')
for i,sel in enumerate(['&ARGS_GET_NAMES','&ARGS_POST_NAMES','&ARGS_NAMES','&ARGS_GET','&ARGS_POST','ARGS_GET_NAMES','ARGS_POST_NAMES','ARGS_NAMES','ARGS_GET_NAMES:apple','ARGS_POST_NAMES:apple']):
 s='SecRuleEngine On\nSecRequestBodyAccess On\n'
 for phase in [1,2]:
  ops=[f'@eq {n}' for n in range(7)] if sel.startswith('&') else ['@streq apple','@streq pear','@streq 2']
  for j,op in enumerate(ops):
   rid=10000+i*100+phase*10+j
   label=f'{sel} p{phase} {op}'
   s+=f'SecRule {sel} "{op}" "id:{rid},phase:{phase},pass,log,msg:\'{label}\',logdata:\'fruit-observation\'"\n'
 (p/'configs'/f'{i:02d}.conf').write_text(s)
(p/'minimal.conf').write_text('SecRuleEngine On\nSecRule &ARGS_GET_NAMES "@eq 0" "id:11001,phase:1,pass,log,msg:\'empty count\'"\n')
