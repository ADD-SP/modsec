from pathlib import Path
import hashlib
p=Path('/tmp/fruit2248'); cases=[]
def save(name,s):
 (p/(name+'.conf')).write_bytes(s.encode());(p/(name+'.root')).write_bytes(f'Include {p}/{name}.conf\n'.encode());cases.append(name)
base='SecRuleEngine On\nSecRule REQUEST_URI "@streq /apricot" "id:86242,phase:1,pass,log,msg:\'persimmon\',tag:\'papaya'
save('public-word-eol',base+'"\nrambutan\n')
save('public-literal-cr',base+'" ram\rbutan')
for label in ['papaya','guava']:
 for ending,e in [('lf','\n'),('crlf','\r\n')]:
  first=f'SecRuleEngine On{e}SecRule REQUEST_METHOD "@streq PUT" "id:86241,phase:1,pass,log,msg:\'apple\',tag:\'apple\'"{e}'
  second=f'SecRule REQUEST_URI "@streq /apricot" "id:86242,phase:1,pass,log,msg:\'persimmon\',tag:\'{label}'
  for shape,tail in [('word','"'+e+'rambutan'),('literal-cr','" ram\rbutan')]:
   for final in [False,True]: save(f'{label}-{ending}-{shape}-'+('eol' if final else 'noeol'),first+second+tail+(e if final else ''))
for ending,e in [('lf','\n'),('crlf','\r\n')]:
 second=f'SecRule REQUEST_URI "@streq /apricot" "id:86242,phase:1,pass,log,msg:\'persimmon\',tag:\'papaya'
 sibling=f'SecRule REQUEST_METHOD "@streq GET" "id:86244,phase:1,pass,log,msg:\'pear\',tag:\'pear\'"{e}'
 for shape,tail in [('open-next','"'+e),('closed-next','\'"'+e)]:save(ending+'-'+shape,'SecRuleEngine On'+e+second+tail+sibling)
(p/'cases.txt').write_text('\n'.join(cases)+'\n');(p/'prefix.conf').write_text('# starfruit\n')
files=[p/(n+ext) for n in cases for ext in ['.conf','.root']]+[p/'cases.txt',p/'prefix.conf']
(p/'fixtures.sha256').write_text(''.join(hashlib.sha256(f.read_bytes()).hexdigest()+'  '+str(f)+'\n' for f in files))
