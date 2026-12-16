from pathlib import Path
p=Path('/tmp/t1645-measure'); f=p/'fixtures'
(f/'unused').unlink(missing_ok=True)
def rule(i,actions,method='PATCH'):
 return f'SecRule REQUEST_METHOD "@streq {method}" "id:{i},phase:1,pass,{actions}"\n'
def write(name,body): (f/(name+'.conf')).write_text('SecRuleEngine On\n'+body)
tail=rule(976099,"log,msg:'plum-tail'")
seed=rule(976000,'nolog,setvar:TX.fruit=pear')
write('01-fresh-literal',rule(976001,"log,msg:'lychee',logdata:'self=%{RULE:msg}'")+tail)
write('02-absent-message',rule(976002,"log,logdata:'self=%{RULE:msg}'")+tail)
write('03-template-present',seed+rule(976003,"log,msg:'fruit-%{TX.fruit}',logdata:'self=%{RULE:msg};fruit=%{TX.fruit}'")+tail)
write('04-template-absent',rule(976004,"log,msg:'fruit-%{TX.absent}',logdata:'self=%{RULE:msg}'")+tail)
write('05-template-empty',rule(976005,"log,msg:'%{TX.absent}',logdata:'self=%{RULE:msg}'")+tail)
write('06-literal-data',rule(976006,"log,msg:'rambutan',logdata:'self=rambutan'")+tail)
for n,msg,prefix in [('07-assignment-literal',"msg:'quince',",''),('08-assignment-template',"msg:'fruit-%{TX.fruit}',",seed),('09-assignment-absent','', '')]:
 write(n,prefix+rule(976007,'log,'+msg+"setvar:TX.copied=%{RULE:msg},logdata:'self=%{RULE:msg};copy=%{TX.copied}'")+'SecRule &TX:copied "@eq 1" "id:976008,phase:1,pass,log,msg:\'copy-present\',logdata:\'copy=%{TX.copied}\'"\n'+tail)
write('10-nolog-assignment',rule(976010,"nolog,msg:'guava',setvar:TX.copied=%{RULE:msg},logdata:'self=%{RULE:msg}'")+rule(976011,"log,msg:'witness',logdata:'copy=%{TX.copied}'")+tail)
write('11-prior-message',rule(976012,"log,msg:'previous-apple'")+rule(976013,"log,msg:'current-pear',logdata:'self=%{RULE:msg}'")+tail)
write('12-unknown-logdata',rule(976014,"log,msg:'apricot',logdata:'self=%{REQUEST_BASENMAE}'")+tail)
write('13-unknown-rule-member',rule(976015,"log,msg:'apricot',logdata:'self=%{RULE:unknown}'")+tail)
write('14-known-rule-rev',rule(976016,"log,rev:'7',msg:'apricot',logdata:'self=%{RULE:rev}'")+tail)
write('15-known-request-method',rule(976017,"log,msg:'apricot',logdata:'self=%{REQUEST_METHOD}'")+tail)
for n,msg,prefix in [('16-assignment-only-literal',"msg:'quince',",''),('17-assignment-only-template',"msg:'fruit-%{TX.fruit}',",seed),('18-assignment-only-absent','', '')]:
 write(n,prefix+rule(976018,'nolog,'+msg+'setvar:TX.copied=%{RULE:msg}')+rule(976019,"log,msg:'witness',logdata:'copy=%{TX.copied}'")+tail)
