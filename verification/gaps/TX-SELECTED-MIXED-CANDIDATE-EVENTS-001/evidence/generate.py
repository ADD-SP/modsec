from pathlib import Path
root=Path('/tmp/paired2057')
for case,seeds in {
 'single':[('a','POMELO')],
 'ordered':[('a','POMELO'),('z','YUZU')],
 'reversed':[('z','YUZU'),('a','POMELO')],
 'mixed_last':[('a','POMELO'),('z','CITRON')],
 'mixed_first':[('a','CITRON'),('z','YUZU')],
 'all_match':[('a','CITRON'),('z','CITRON')],
 'absent':[],
}.items():
 lines=['SecRuleEngine On',
 'SecAction "id:204300,phase:1,pass,nolog,setvar:TX.expected=%{REQUEST_METHOD}'+''.join(',setvar:TX.citrus_'+k+'='+v for k,v in seeds)+'"',
 'SecRule REQUEST_METHOD "@streq POMELO" "id:204301,phase:1,pass,log,msg:\'method-control\'"']
 def rule(target,op,id,msg,extra=''):
  lines.append(f'SecRule {target} "{op}" "id:{id},phase:1,pass,log,msg:\'{msg}\',logdata:\'%{{MATCHED_VAR_NAME}}|%{{MATCHED_VAR}}\'{extra}"')
 rule('TX:/^citrus_/','!@streq CITRON',204310,'selected-wrong',',setvar:TX.wrong=%{MATCHED_VAR_NAME}')
 rule('TX:wrong','@rx .+',204311,'later-name-witness')
 rule('TX:/^citrus_/','@streq CITRON',204312,'selected-equal')
 rule('TX:/^citrus_/','!@streq %{REQUEST_METHOD}',204313,'selected-method')
 rule('TX:citrus_a','!@streq CITRON',204314,'literal-wrong')
 rule('TX:citrus_a','!@streq POMELO',204315,'literal-equal-negative')
 rule('TX:/^citrus_a$/','!@streq POMELO',204316,'single-equal-negative')
 rule('TX:/^citrus_a$/','@streq POMELO',204317,'single-equal-positive')
 rule('TX:/^citrus_/','@streq LIME',204318,'nonmatch')
 rule('TX:/^citrus_none$/','!@streq CITRON',204319,'absent-negative')
 rule('TX:wrong','@rx .+',204320,'late-retained-name')
 (root/(case+'.conf')).write_text('\n'.join(lines)+'\n')
