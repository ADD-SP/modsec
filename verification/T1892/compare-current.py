from pathlib import Path
import json
root=Path('/tmp/t1892')
def parse(name,native):
 out={}; case=None; tx=None
 for line in (root/name).read_text().splitlines():
  f=line.split('\t')
  if f[0]=='CASE': case=out.setdefault(f[1],{'tx':{}})
  elif f[0]=='LOAD': case['accept']=int(f[1])>=0 if native else f[1]=='OK'
  elif f[0]=='TX': tx=case['tx'].setdefault(f[1],{'messages':[],'returns':[]})
  elif f[0]=='MSG': tx['messages'].append(f[1:])
  elif f[0]=='RETURN': tx['returns'].append(f[1:])
  elif f[0]=='TXGET': tx['get']=f[1]
 return out
n=parse('native-current.txt',True);r=parse('rust-current.txt',False)
assert n.keys()==r.keys()
for k in n:
 assert n[k]['accept']==r[k]['accept'],k
 if not n[k]['accept']:
  print(k,'BOTH REJECT'); continue
 for t in ['0','1']:
  a=n[k]['tx'][t];b=r[k]['tx'][t]
  assert a['messages']==b['messages'],(k,t,a,b)
  assert a['returns']==[['1','1','1','1']],(k,t)
  assert b['returns']==[['connection','Continue'],['headers','Continue'],['body','Continue']],(k,t)
  assert b['get']=='kiwi'
  assert a['messages'][-1]==['final-readback','kiwi']
 assert n[k]['tx']['0']==n[k]['tx']['1']
 assert r[k]['tx']['0']==r[k]['tx']['1']
 print(k,'MATCH x2',json.dumps(n[k]['tx']['0']['messages']))
print('PASS: 12 admission comparisons; 20 transaction ordered message+macro readback comparisons. Fresh repeat equality; Rust direct TXGET kiwi each.')
print('Native raw replay unchanged:',(root/'native-current.txt').read_bytes()==(root/'native.txt').read_bytes())
