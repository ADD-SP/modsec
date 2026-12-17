from pathlib import Path
import hashlib
p=Path('/tmp/probe2308');names=[]
base='SecRuleEngine On\nSecRule REQUEST_METHOD "@streq OPTIONS" "id:729201,phase:1,pass,log,msg:\'kumquat\',tag:\'olive\'"\nSecRule REQUEST_URI "@streq /pomelo" "id:729202,phase:1,pass,log,msg:\'satsuma\',logdata:\'mulberry\',tag:\'fig\',tag:\'fig\',tag:\'tamarillo'
closed='SecRule REQUEST_METHOD "@streq GET" "id:729203,phase:1,pass,log,msg:\'bilberry\',tag:\'medlar\'"'
for ending,en in [('\n','lf'),('\r\n','crlf')]:
 for final,fn in [('', 'noend'),(ending,'end')]:
  for shape,text in [('literal','SecFruit blueberry'),('pair','mango papaya'),('triple','plum pear peach'),('spaces','mango   papaya'),('tabs','mango\tpapaya'),('leading','  mango papaya'),('trailing','mango papaya  '),('ordinary','boysenberry'),('following','boy\rsenberry'),('closed',closed),('open_next',closed)]:
   name=f'{en}-{fn}-{shape}';names.append(name)
   tail=("'" if shape=='closed' else '')+'"'+ending+text+final
   (p/(name+'.conf')).write_bytes((base.replace('\n',ending)+tail).encode())
   (p/(name+'.root')).write_text(f'Include {p}/{name}.conf\n')
(p/'prefix.conf').write_bytes(b'# mulberry\n')
(p/'cases.txt').write_text('\n'.join(names)+'\n')
(p/'inputs.tsv').write_text('OPTIONS\t/pomelo\nGET\t/pomelo\nOPTIONS\t/elsewhere\nOPTIONS\t/pomelo\nGET\t/guava\n')
files=sorted([*p.glob('*.conf'),*p.glob('*.root'),p/'cases.txt',p/'inputs.tsv'])
(p/'fixtures.sha256').write_text(''.join(hashlib.sha256(f.read_bytes()).hexdigest()+'  '+str(f)+'\n'for f in files))
