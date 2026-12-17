from pathlib import Path
import json
p=Path(__file__).parent

def read(label,engine):
 rows={};case=None;row=None;returns=[]
 for line in (p/f'{label}.{engine}.raw').read_text().splitlines():
  a=line.split('\t')
  if a[0]=='CASE':case=a[1]
  elif a[0]=='TX':row=(case,int(a[1]));rows[row]=[]
  elif a[0]=='MSG':rows[row].append(a[1:])
  elif a[0]=='RETURN':returns.append(a[1:])
 assert len(rows)==99,(label,engine,len(rows))
 assert all(a[1]==('1' if engine=='native' else 'Continue') for a in returns)
 for i in range(9):
  expected=[]
  if i not in (6,7):expected.append(['uri',''])
  if i in (0,2,7):expected.append(['method',''])
  expected.append(['status',''])
  assert rows['adapter',i]==expected,(engine,i,rows['adapter',i],expected)
 if engine=='native':
  for i in (0,2):assert [x[1] for x in rows['original',i]]==['n=1;capture=quince','n=2;capture=QUINCE','n=3;capture=quince','n=3;capture=quince']
  for i in (1,8):assert rows['original',i]==[['final','n=0;capture=']]
 (p/f'{label}.{engine}.normalized.json').write_text(json.dumps([{'case':k[0],'row':k[1],'messages':v} for k,v in rows.items()],indent=2)+'\n')
 return rows
out={}
for label in ('before','after'):
 if not (p/f'{label}.rust.raw').exists():continue
 r=read(label,'rust');n=read(label,'native');bad=[list(k) for k in r if r[k]!=n[k]]
 out[label]={'pairs':len(r),'equal':len(r)-len(bad),'unequal':bad,'adapter_and_stage_assertions':'passed'}
if 'after' in out:
 b=read('before','native');a=read('after','native');assert a==b
 out['native_repeated_same']=True
 out['newly_unequal']=[k for k in out['after']['unequal'] if k not in out['before']['unequal']]
(p/'comparison.json').write_text(json.dumps(out,indent=2)+'\n')
print(json.dumps(out))
