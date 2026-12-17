from pathlib import Path
p=Path(__file__).parent
(p/'inputs.txt').write_text('POST /fruit/t2145 HTTP/1.1\nGET /fruit/t2145 HTTP/1.1\nPOST /fruit/t2145 HTTP/1.1\n')
# Each configuration has one ordinary assignment, observable same-phase read,
# subsequent binding, then later-phase read and a fresh transaction.
for name,rhs in [('literal','plum'),('tx','%{TX.seed}'),('colon','%{RESOURCE:pulp}'),('dot','%{RESOURCE.pulp}')]:
 for binding in ['unbound','bound','late','empty']:
  lines=['SecRuleEngine On', 'SecAction "id:954001,phase:1,pass,nolog,setvar:tx.seed=plum"']
  if binding=='bound': lines+=['SecAction "id:954002,phase:1,pass,nolog,initcol:resource=fruit-box"','SecAction "id:954003,phase:1,pass,nolog,setvar:resource.pulp=pear"']
  if binding=='empty': lines+=['SecAction "id:954002,phase:1,pass,nolog,initcol:resource=%{TX.absent}"']
  lines += [f'SecRule REQUEST_METHOD "@streq POST" "id:954004,phase:1,pass,log,msg:\'write\',setvar:resource.juice={rhs}"']
  def read(i,phase,label):
   return f'SecAction "id:{i},phase:{phase},pass,log,msg:\'{label}\',logdata:\'pulp=%{{RESOURCE:pulp}};juice=%{{RESOURCE:juice}}\'"'
  lines += [read(954005,1,'before-bind'), 'SecRule &RESOURCE:juice "@eq 1" "id:954006,phase:1,pass,log,msg:\'juice count1\'"']
  if binding=='late': lines+=['SecAction "id:954007,phase:1,pass,nolog,initcol:resource=fruit-box"']
  lines += [read(954008,1,'after-bind'),read(954009,2,'phase2-before'), 'SecRule REQUEST_METHOD "@streq POST" "id:954010,phase:2,pass,nolog,setvar:resource.peel=apple"', 'SecAction "id:954011,phase:2,pass,log,msg:\'phase2-after\',logdata:\'juice=%{RESOURCE:juice};peel=%{RESOURCE:peel}\'"',read(954012,3,'phase3'),read(954013,5,'phase5')]
  (p/'cases'/f'{binding}-{name}.conf').write_text('\n'.join(lines)+'\n')
