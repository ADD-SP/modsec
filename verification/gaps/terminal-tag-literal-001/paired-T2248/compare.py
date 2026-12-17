import json
from pathlib import Path
p=Path('/tmp/fruit2248')
def read(name):
 d={};cur=None;tx=None
 for l in (p/(name+'.raw')).read_text().splitlines():
  v=l.split('\t')
  if v[0]=='CASE':cur=d.setdefault(tuple(v[1:]),{'messages':[],'stages':[],'origins':[]});tx=None
  elif v[0]=='LOAD':cur['load']=v[1]
  elif v[0]=='TX':tx=v[1]
  elif v[0]=='MSG':
   cur['messages'].append([tx]+v[1:7]);cur['origins'].append([tx,v[1],v[2]]+v[7:])
  elif v[0]=='STAGE':cur['stages'].append([tx]+v[1:])
 return d
n,r=read('native'),read('rust')
out=[]
for key,a in n.items():
 b=r[key]
 # Map public API representation, preserve stage order. URI setup is Rust constructor.
 ns=[[t,s,'Continue' if v=='1' else v] for t,s,v in a['stages'] if s!='uri']
 rs=[[t,s,'Continue' if v=='Ok(Continue)' else v] for t,s,v in b['stages']]
 differences=[]
 if a['load']!=b['load']:differences.append('load')
 if a['load']==b['load']=='OK':
  if a['messages']!=b['messages']:differences.append('messages')
  if ns!=rs:differences.append('stages')
  if key[1]!='text' and a['origins']!=b['origins']:differences.append('origins')
 out.append({'case':key[0],'mode':key[1],'native_load':a['load'],'rust_load':b['load'],'diff':differences})
(p/'normalized.json').write_text(json.dumps({'native':{str(k):v for k,v in n.items()},'rust':{str(k):v for k,v in r.items()},'comparison':out},indent=2))
(p/'summary.tsv').write_text('\n'.join('\t'.join([o['case'],o['mode'],o['native_load'],o['rust_load'],','.join(o['diff']) or 'equal']) for o in out)+'\n')
from collections import Counter
print(Counter(tuple(o['diff']) for o in out))
for o in out:
 if o['diff']:print(o)
for case in ['public-word-eol','public-literal-cr']:
 for mode in ['text','file','include']:
  for label,d in [('native',n),('rust',r)]:
   a=d[(case,mode)]; msgs=[x for x in a['messages'] if x[0]=='0' and x[1]=='request_headers' and x[2]=='86242']
   print(case,mode,label,a['load'],[x[5] for x in msgs])
print('native accepted',sum(v['load']=='OK' for v in n.values()))
print('Rust paired accepted',sum(v['load']=='OK' for k,v in r.items() if k in n))
print('Rust extra accepted',sum(v['load']=='OK' for k,v in r.items() if k not in n))
