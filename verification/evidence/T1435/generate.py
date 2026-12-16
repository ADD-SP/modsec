from pathlib import Path
p=Path(__file__).resolve().parent
families=['REQUEST_HEADERS_NAMES','REQUEST_HEADERS','RESPONSE_HEADERS_NAMES','RESPONSE_HEADERS']
rules=['SecRuleEngine On']
for phase in [1,3]:
 for i,f in enumerate(families):
  key=f'{f}:x-fruit-stand'; stem=f'p{phase}f{i}'; id=phase*100+i*10
  rules += [f'''SecAction "id:{id},phase:{phase},pass,log,msg:'ordinary=%{{{key}}}',logdata:'data=%{{{key}}}',setvar:TX.{stem}=%{{{key}}}"''',
   f'''SecRule TX:{stem} "@rx ^.*$" "id:{id+1},phase:{phase},pass,log,msg:'later=%{{TX.{stem}}}',logdata:'candidate=%{{MATCHED_VAR}}'"''',
   f'''SecRule {f}:x-fruit-stand "@rx ^.*$" "id:{id+2},phase:{phase},pass,log,msg:'candidate=%{{MATCHED_VAR}};scalar=%{{{key}}}',logdata:'name=%{{MATCHED_VAR_NAME}}'"''',
   f'''SecRule {f} "@rx ^.*$" "id:{id+3},phase:{phase},pass,log,msg:'unkeyed-candidate=%{{MATCHED_VAR}}',logdata:'name=%{{MATCHED_VAR_NAME}}'"''',
   f'''SecRule &{f}:x-fruit-stand "@ge 0" "id:{id+4},phase:{phase},pass,log,msg:'count=%{{MATCHED_VAR}}',logdata:'count'"''']
  for j,value in enumerate(['X-Fruit-Stand','x-Fruit-Stand','apple','pear','']):
   for k,target in enumerate([f+':x-fruit-stand',f]):
    rules += [f'''SecRule {target} "{'@streq '+value if value else '@rx ^$'}" "id:{phase*1000+i*100+j*2+k},phase:{phase},pass,log,msg:'exact=%{{MATCHED_VAR}}',logdata:'predicate={value}'"''']
  if i == 1:
   rules += [f'''SecAction "id:{phase*1000+500+i},phase:{phase},pass,log,msg:'dot=%{{{f}.x-fruit-stand}}',logdata:'dot=%{{{f}.x-fruit-stand}}',setvar:TX.dot{phase}{i}=%{{{f}.x-fruit-stand}}"''',f'''SecRule TX:dot{phase}{i} "@rx ^.*$" "id:{phase*1000+510+i},phase:{phase},pass,log,msg:'dot-later=%{{TX.dot{phase}{i}}}',logdata:'candidate=%{{MATCHED_VAR}}'"''']
 if phase==3:
  for i in range(4): rules += [f'''SecRule TX:p1f{i} "@rx ^.*$" "id:{390+i},phase:3,pass,log,msg:'early=%{{TX.p1f{i}}}',logdata:'candidate=%{{MATCHED_VAR}}'"''']
(p/'shared.conf').write_text('\n'.join(rules)+'\n')
(p/'inputs.tsv').write_text('AB\tX-Fruit-Stand=apple\tx-Fruit-Stand=pear\nBA\tx-Fruit-Stand=pear\tX-Fruit-Stand=apple\nAB_reverse_values\tX-Fruit-Stand=pear\tx-Fruit-Stand=apple\nBA_reverse_values\tx-Fruit-Stand=apple\tX-Fruit-Stand=pear\nmissing\nonly_A\tX-Fruit-Stand=apple\nonly_B\tx-Fruit-Stand=pear\nempty_value\tX-Fruit-Stand=\nvalue_only\tX-Orchard=X-Fruit-Stand\nfresh\tX-Fruit-Stand=apple\n')
