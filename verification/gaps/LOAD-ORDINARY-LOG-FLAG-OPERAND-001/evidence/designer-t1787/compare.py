import json,re,pathlib,csv,collections
p=pathlib.Path(__file__).parent
native=json.loads((p/'observations.json').read_text())
def messages(raw, rust=False):
 out=[]
 for line in raw.splitlines():
  if not line.startswith('MESSAGE '):continue
  if rust:
   m=re.fullmatch(r'MESSAGE id=(\d+) message=(None|Some\("(?:[^"\\]|\\.)*"\)) data=(None|Some\("(?:[^"\\]|\\.)*"\))',line)
   assert m,line
   def val(s):return '' if s=='None' else json.loads(s[5:-1])
   out.append([int(m[1]),val(m[2]),val(m[3])])
  else:
   m=re.fullmatch(r'MESSAGE id=(\d+) message=("(?:[^"\\]|\\.)*") data=("(?:[^"\\]|\\.)*")',line)
   assert m,line
   out.append([int(m[1]),json.loads(m[2]),json.loads(m[3])])
 return out
def rust(name):
 out={}
 for chunk in (p/name).read_text().split('CASE ')[1:]:
  header,raw=chunk.split('\n',1)
  m=re.fullmatch(r'fixture=(\S+) api=(\S+)',header);assert m,header
  out[(m[1],m[2])]={'accept':raw.startswith('LOAD accept\n'),'messages':messages(raw,True),'raw':raw.rstrip()}
 return out
before=rust('rust-before.raw');after=rust('rust-after.raw')
rows=[]
for n in native:
 if n['api']!='text':continue
 name=n['fixture'];b=before[name,'text'];a=after[name,'text'];accept=n['load_result']>=0
 assert all(before[name,api]['accept']==b['accept'] and after[name,api]['accept']==a['accept'] for api in ('named','file'))
 assert all(before[name,api]['messages']==b['messages'] and after[name,api]['messages']==a['messages'] for api in ('named','file'))
 nm=messages(n['raw'])
 rows.append(dict(fixture=name,native_accept=accept,before_accept=b['accept'],after_accept=a['accept'],native_messages=nm,before_messages=b['messages'],after_messages=a['messages'],load_changed=b['accept']!=a['accept'],before_load_diff=accept!=b['accept'],after_load_diff=accept!=a['accept'],before_messages_diff=accept and b['accept'] and nm!=b['messages'],after_messages_diff=accept and a['accept'] and nm!=a['messages']))
(p/'comparison.json').write_text(json.dumps(rows,indent=2)+'\n')
with (p/'comparison.csv').open('w') as f:
 w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
summary={key:sum(bool(r[key]) for r in rows) for key in rows[0] if key not in ('fixture','native_messages','before_messages','after_messages')}
print(json.dumps(summary,indent=2))
for key in ('load_changed','after_load_diff','after_messages_diff'):
 print(key,':',', '.join(r['fixture'] for r in rows if r[key]))
