import json
from pathlib import Path
from collections import Counter
p=Path('/tmp/probe2308')
def parse(file):
 out={};tx=None
 for line in (p/file).read_text().splitlines():
  a=line.split('\t')
  if a[0]=='CASE':key=tuple(a[1:]);c=out.setdefault(key,dict(messages=[],origins=[],calls=[]));tx=None
  elif a[0]=='LOAD':c['admission']=a[1];c['load_raw']=a[2:]
  elif a[0]=='ERROR':c['error']=bytes.fromhex(a[1]).decode()
  elif a[0]=='TX':tx=a[1]
  elif a[0]=='CALL':c['calls'].append([tx]+a[1:])
  elif a[0]=='MSG':
   c['messages'].append([tx]+a[1:7])
   c['origins'].append([tx]+a[1:3]+a[7:])
 return out
n,r=map(parse,['native.raw','rust.raw'])
rows=[]
for key,a in n.items():
 b=r[key];diff=[]
 if a['admission']!=b['admission']:diff.append('admission')
 if a['admission']==b['admission']=='OK':
  if a['messages']!=b['messages']:diff.append('messages')
  ac=[[t,s,'Continue' if v=='1' else v]for t,s,v in a['calls']if s!='uri']
  bc=[[t,s,'Continue' if v=='Ok(Continue)' else v]for t,s,v in b['calls']]
  if ac!=bc:diff.append('phase')
  if key[1]!='text' and a['origins']!=b['origins']:diff.append('origin')
 rows.append([*key,a['admission'],b['admission'],','.join(diff)or'equal'])
(p/'summary.tsv').write_text('\n'.join('\t'.join(x)for x in rows)+'\n')
(p/'normalized.json').write_text(json.dumps({'native':{str(k):v for k,v in n.items()},'rust':{str(k):v for k,v in r.items()}},indent=2))
print('Paired:',len(rows),Counter((x[2],x[3],x[4])for x in rows))
for mode in ['text','file','include','ordered','after_good','after_bad']:
 print(mode,Counter((x[2],x[3],x[4])for x in rows if x[1]==mode))
# Independent known answers: non-boundary forms, complete request matching/missing and repeated tx.
snapshots=0
for who,data in [('native',n),('rust',r)]:
 for (name,mode),c in data.items():
  if c['admission']!='OK' or mode not in ['text','file','include','ordered','memory_include']:continue
  for i,(method,uri)in enumerate([('OPTIONS','/pomelo'),('GET','/pomelo'),('OPTIONS','/elsewhere'),('OPTIONS','/pomelo'),('GET','/guava')]):
   ids=(['926402']if uri=='/guava'else[])if name=='minimal-cr-line'else (['729201']if method=='OPTIONS'else[])+(['729202']if uri=='/pomelo'else[])+(['729203']if name.endswith('-closed')and method=='GET'else[])
   for stage in ['request_headers','request_body','response_headers','response_body','logging']:
    actual=[m[2]for m in c['messages']if m[0]==str(i)and m[1]==stage]
    assert actual==ids,(who,name,mode,i,stage,actual,ids)
    snapshots+=1
  for tx,stage,v in c['calls']:assert v==('1'if who=='native'else'Ok(Continue)')
for key,c in r.items():
 name,mode=key
 if mode=='include':
  other=r[(name,'memory_include')]
  for f in ['admission','messages','origins','calls']:assert c[f]==other[f],(name,f)
print('Known-answer transaction/stage snapshots:',snapshots)
