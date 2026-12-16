from pathlib import Path
p=Path(__file__).parent/'fixtures'
for dest in ['TX','GLOBAL']:
 for state,rhs in [('absent','%{TX.apple}'),('empty','%{TX.apple}'),('present','%{TX.apple}'),('embedded','raw-%{TX.apple}-tail'),('miss-fresh','%{TX.apple}')]:
  lines=['SecRuleEngine On']
  if dest=='GLOBAL':lines+=['SecAction "id:162410,phase:1,pass,nolog,initcol:global=fruit"']
  if state in ['empty','present','miss-fresh']:
   value='pear' if state in ['present','miss-fresh'] else ''
   lines += [f'SecAction "id:162411,phase:1,pass,nolog,setvar:TX.apple={value}"']
  assignment=f'setvar:{dest}.rind={rhs}'
  if state=='miss-fresh':lines += [f'SecRule REQUEST_METHOD "@streq POST" "id:162412,phase:1,pass,nolog,{assignment}"']
  else:lines += [f'SecAction "id:162412,phase:1,pass,nolog,{assignment}"']
  lines += [f'SecRule &{dest}:rind "@eq 1" "id:162413,phase:1,pass,log,msg:\'immediate-one\',logdata:\'raw=%{{MATCHED_VAR}};scalar=%{{{dest}.rind}}\'"',
   f'SecRule &{dest}:rind "@eq 0" "id:162414,phase:1,pass,log,msg:\'immediate-zero\'"',
   f'SecRule REQUEST_METHOD "@unconditionalMatch" "id:162415,phase:1,pass,log,msg:\'later\',logdata:\'rind=%{{{dest}.rind}};source=%{{TX.apple}}\'"',
   f'SecRule &{dest}:plum "@eq 0" "id:162416,phase:1,pass,log,msg:\'count-control\'"']
  (p/f'{dest.lower()}-{state}.conf').write_text('\n'.join(lines)+'\n')
