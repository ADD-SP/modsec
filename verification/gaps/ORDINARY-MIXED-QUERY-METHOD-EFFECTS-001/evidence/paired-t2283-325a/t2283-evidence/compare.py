from pathlib import Path
import json,sys
p=Path('/tmp/t2283-evidence'); label=sys.argv[1]
def parse(f):
 records=[]
 for line in f.read_text().splitlines():
  a=line.split('\t')
  if a[0]=='SNAP':records.append({'tx':int(a[1]),'phase':int(a[2]),'messages':[]})
  elif a[0]=='M':records[-1]['messages'].append({'id':int(a[1]),'msg':bytes.fromhex(a[2]).decode(),'data':bytes.fromhex(a[3]).decode()})
 return records
summary=[];allrec={};diff=[]
for conf in sorted((p/'rules').glob('*.conf')):
 name=conf.stem;n=parse(p/'raw'/f'native-{name}.out');r=parse(p/'raw'/f'{label}-{name}.out');assert len(n)==len(r)
 allrec[name]={'native':n,label:r}
 for x,y in zip(n,r):
  assert (x['tx'],x['phase'])==(y['tx'],y['phase'])
  if x!=y:diff.append({'fixture':name,'native':x,label:y})
 summary.append({'fixture':name,'snapshots':len(n),'equal':sum(x==y for x,y in zip(n,r))})
(p/f'{label}-normalized.json').write_text(json.dumps(allrec,indent=2));(p/f'{label}-differences.json').write_text(json.dumps(diff,indent=2));(p/f'{label}-summary.json').write_text(json.dumps(summary,indent=2))
print(json.dumps(summary)); print('TOTAL',sum(x['snapshots'] for x in summary),'equal',sum(x['equal'] for x in summary))
