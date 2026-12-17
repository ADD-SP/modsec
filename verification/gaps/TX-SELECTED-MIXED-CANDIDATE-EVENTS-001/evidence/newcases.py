from pathlib import Path
from itertools import permutations
root=Path('/tmp/paired2057')
for n,vals in enumerate(permutations(['UGLI','CITRON','TANGELO'])):
 for rev in [False,True]:
  seeds=list(zip(['a','m','z'],vals))
  if rev: seeds.reverse()
  lines=['SecRuleEngine On','SecAction "id:205700,phase:1,pass,nolog'+''.join(',setvar:TX.label_'+k+'='+v for k,v in seeds)+'"']
  def rule(target,op,id,msg,extra=''):
   lines.append(f'SecRule {target} "{op}" "id:{id},phase:1,pass,log,msg:\'{msg}\',logdata:\'%{{MATCHED_VAR_NAME}}|%{{MATCHED_VAR}}\'{extra}"')
  rule('REQUEST_METHOD','@streq CITRON',205701,'method-control')
  rule('TX:/^label_/','!@streq CITRON',205710,'mixed-negative',',setvar:TX.n=%{MATCHED_VAR_NAME},setvar:TX.v=%{MATCHED_VAR}')
  rule('TX:n','@rx .+',205711,'name-witness')
  rule('TX:v','@rx .+',205712,'value-witness')
  rule('TX:/^label_/','@streq CITRON',205713,'equal-positive')
  rule('TX:/^label_/','!@streq %{REQUEST_METHOD}',205714,'dynamic-negative',',setvar:TX.d=%{MATCHED_VAR_NAME}')
  rule('TX:d','@rx .+',205715,'dynamic-witness')
  rule('TX:/^label_/','!@streq DRAGONFRUIT',205716,'all-wrong',',setvar:TX.aw=%{MATCHED_VAR_NAME}')
  rule('TX:aw','@rx .+',205717,'all-wrong-witness')
  rule('TX:/^label_none$/','!@streq CITRON',205718,'absent-negative')
  rule('TX:/^label_/','@streq DRAGONFRUIT',205719,'positive-wrong')
  rule('TX:n','@rx .+',205720,'late-name')
  rule('TX:v','@rx .+',205721,'late-value')
  (root/f'three_{n}_{int(rev)}.conf').write_text('\n'.join(lines)+'\n')
base=(root/'three_0_0.conf').read_text()
(root/'three_all_equal.conf').write_text(base.replace('TX.label_a=UGLI','TX.label_a=CITRON').replace('TX.label_z=TANGELO','TX.label_z=CITRON'))
(root/'three_single.conf').write_text(base.replace(',setvar:TX.label_m=CITRON,setvar:TX.label_z=TANGELO',''))
(root/'three_absent.conf').write_text(base.replace(',setvar:TX.label_a=UGLI,setvar:TX.label_m=CITRON,setvar:TX.label_z=TANGELO',''))
(root/'phase_two.conf').write_text('\n'.join([
 'SecRuleEngine On',
 'SecAction "id:206000,phase:1,pass,nolog,setvar:TX.label_a=POMELO,setvar:TX.label_m=CITRON,setvar:TX.label_z=TANGELO"',
 "SecRule TX:/^label_/ \"!@streq CITRON\" \"id:206010,phase:2,pass,log,msg:'phase-two-negative',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}',setvar:TX.n=%{MATCHED_VAR_NAME},setvar:TX.v=%{MATCHED_VAR}\"",
 "SecRule TX:n \"@streq TX:label_z\" \"id:206011,phase:2,pass,log,msg:'phase-two-name-witness',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"",
 "SecRule TX:v \"@streq TANGELO\" \"id:206012,phase:2,pass,log,msg:'phase-two-value-witness',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"",
 "SecRule TX:/^missing_/ \"!@streq CITRON\" \"id:206013,phase:2,pass,log,msg:'absent-control'\"",
 "SecRule TX:/^label_/ \"@streq DRAGONFRUIT\" \"id:206014,phase:2,pass,log,msg:'positive-wrong-control'\"",
])+'\n')
