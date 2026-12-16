import json,shlex
from pathlib import Path
p=Path('/tmp/t1427')
def parse(path):
 cases={}; current=None
 for line in path.read_text().splitlines():
  if line.startswith('CASE '):
   current=line.split()[1]; cases[current]=[]
  elif line.startswith('MESSAGE '):
   _,id,msg,data=shlex.split(line); cases[current].append((int(id),msg,data))
 return cases
normalized={}
for fixture in ['original','minimal']:
 n=parse(p/f'{fixture}.native.out'); r=parse(p/f'{fixture}.rust.out')
 assert list(n)==list(r)==['fig','pear','grape','fresh_fig','berry']
 for case in n:
  if fixture=='original':
   only_n=[x for x in n[case] if x not in r[case]]
   only_r=[x for x in r[case] if x not in n[case]]
   assert only_n==[(1427004,'p1-REQBODY_ERROR-empty','value=[]')],only_n
   assert only_r==[(1427002,'p1-REQBODY_ERROR-zero','value=[0]')],only_r
   assert [x for x in n[case] if x[0]!=1427004]==[x for x in r[case] if x[0]!=1427002]
  else:
   assert n[case]==[(1427034,'retained','body=[]'),(1427037,'direct-empty','')]
   assert r[case]==[(1427034,'retained','body=[]'),(1427035,'direct-zero','')]
  print(f'{fixture}/{case}: confirmed native direct-empty vs Rust direct-zero; all other ordered messages equal')
 native_host=[x for x in (p/f'{fixture}.native.out').read_text().splitlines() if x.startswith('HOST')]
 assert len(native_host)==35
 assert all('rc=1 intervention=0 status=200 disruptive=0 pause=0 url="" log=""' in x for x in native_host)
 rust_host=[x for x in (p/f'{fixture}.rust.out').read_text().splitlines() if x.startswith('HOST')]
 assert len(rust_host)==20
 assert all(x.endswith('Ok(())' if x.startswith('HOST attach ') else 'Ok(Continue)') for x in rust_host)
 normalized[fixture]={'native':n,'rust':r}
(p/'normalized.json').write_text(json.dumps(normalized,indent=2)+'\n')
print('PASS: expected pre-fix difference exactly; NOT compatibility pass')
