from pathlib import Path
import re
root=Path(__file__).parent
for conf in sorted((root/'fixtures').glob('*.conf')):
 f=root/'raw'/(conf.stem+'.stdout')
 text=f.read_text()
 assert 'error=""' in text, f
 txs=re.split(r'^transaction=',text,flags=re.M)[1:]
 assert len(txs)==3,f
 for i,t in enumerate(txs):
  assert 'processURI=1\nprocessRequestHeaders=1' in t
  assert 'readback fresh key="" present=0 value="" count=0' in t
  assert 'readback fresh key="fruit" present=0 value="" count=0' in t
  assert 'readback fresh key="seed" present=0 value="" count=0' in t
  assert 'readback after-request-headers key="" present=0 value="" count=0' in t
  msgs=re.findall(r'^message order=(\d+) id=(\d+) msg="([^"]*)" data="([^"]*)"$',t,re.M)
  assert [int(m[0]) for m in msgs]==list(range(1,len(msgs)+1))
  if f.stem=='public-7764104556-empty':
   assert [(m[1],m[2],m[3]) for m in msgs]==[('916980','candidate',''),('916981','continued','')]
   continue
  hit=not f.stem.startswith('conditional') or i==1
  fruit=f.stem.endswith('-named') and hit
  seed=f.stem!='minimal-empty'
  expected=[('9101','pear-before','pear-count')]
  if hit: expected += [('9103','apple-control' if f.stem=='action-no-assignment' else 'apple-assignment','apple-data')]
  expected += [('9104','plum-after',f'pear-count;fruit={"apple" if fruit else ""};seed={"pear" if seed else ""}'),('9121' if seed else '9120',f'peach-seed-count-{int(seed)}','pear-count'),('9123' if fruit else '9122',f'peach-fruit-count-{int(fruit)}','pear-count')]
  if fruit: expected += [('9107','apple-value-visible','pear-count'),('9108','apple-named-visible','fruit=apple')]
  assert [(m[1],m[2],m[3]) for m in msgs]==expected,(f,i,msgs,expected)
  for key,present,value in [('fruit',fruit,'apple' if fruit else ''),('seed',seed,'pear' if seed else '')]:
   assert f'readback after-request-headers key="{key}" present={int(present)} value="{value}" count={int(present)}' in t
 logs=f.with_suffix('.stderr').read_text().splitlines()
 assert all(line.startswith('Server log callback is not set -- ') for line in logs),f
 assert len(logs)==len(re.findall(r'^message order=',text,re.M)),f
 print(f'{f.stem}: 3 fresh transactions, exact ordered ID/msg/data and named counts/readbacks checked')
