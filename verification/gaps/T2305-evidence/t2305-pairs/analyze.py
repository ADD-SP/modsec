from pathlib import Path
import json,sys
p=Path(__file__).parent
out=p/sys.argv[1]
def read(f):
 records={};returns=[];load=None
 for line in f.read_text().splitlines():
  x=line.split('\t')
  if x[0]=='LOAD':load=x[1]
  elif x[0]=='RETURN':returns.append(x[1:]);records.setdefault((x[1],int(x[2])),[])
  elif x[0]=='MESSAGE':records.setdefault((x[1],int(x[2])),[]).append({'index':int(x[3]),'id':int(x[4]),'message':bytes.fromhex(x[5]).decode(),'data':bytes.fromhex(x[6]).decode(),'tags':[bytes.fromhex(t).decode() for t in x[7].split(',') if t]})
 return {'load':load,'returns':returns,'records':[{'case':c,'phase':ph,'messages':m} for (c,ph),m in records.items()]}
norm={};summary={}
for conf in sorted(p.joinpath('fixtures').glob('*.conf')):
 name=conf.stem;n=read(out/(name+'.native.tsv'));r=read(out/(name+'.rust.tsv'));assert n['load']==r['load']=='accepted'
 norm[name]={'native':n,'rust':r};summary[name]={'snapshots':len(n['records']),'equal':sum(a==b for a,b in zip(n['records'],r['records']))}
assertions=[]
def check(label,pred):
 assert pred,label
 assertions.append(label)
def msgs(conf,engine,case,phase=1):return next(x['messages'] for x in norm[conf][engine]['records'] if x['case']==case and x['phase']==phase)
for e in ['native','rust']:
 check(e+' lower exact public case', [(x['id'],x['data']) for x in msgs('case-reduction',e,'lower')]==[(86230,'ARGS_GET:crate')])
 check(e+' nonmatch public case',not msgs('case-reduction',e,'miss'))
 check(e+' fresh public case',not msgs('case-reduction',e,'fresh'))
 for c in ['bare','quoted']:
  check(e+c+' method control',msgs(c,e,'miss')[0]['id']==87301)
  check(e+c+' fresh TX',len(msgs(c,e,'fresh'))==1)
  check(e+c+' original retained',msgs(c,e,'original')[-1]['data']=='1|ARGS_GET:stem|empty/ARGS_GET:stem')
  check(e+c+' duplicates run twice',msgs(c,e,'duplicate',2)[-1]['id']==87305)
  check(e+c+' order unaffected',msgs(c,e,'both')==msgs(c,e,'reversed'))
check('native public uppercase later rule', [x['id'] for x in msgs('case-reduction','native','public-upper')]==[86230,86231])
if sys.argv[1]=='before':
 check('BEFORE Rust public uppercase later rule absent', [x['id'] for x in msgs('case-reduction','rust','public-upper')]==[86230])
 check('BEFORE Rust canonical spelling',msgs('case-reduction','rust','public-upper')[0]['data']=='ARGS_GET:crate')
else:
 check('AFTER exact public all snapshots',norm['case-reduction']['native']['records']==norm['case-reduction']['rust']['records'])
 for c in ['bare','quoted']:check('AFTER '+c+' all snapshots',norm[c]['native']['records']==norm[c]['rust']['records'])
check('native mixed later rule', any(x['id']==87304 for x in msgs('bare','native','mixed',2)))
(out/'normalized.json').write_text(json.dumps(norm,indent=2)+'\n')
(out/'comparison.json').write_text(json.dumps(summary,indent=2)+'\n')
(out/'assertions.txt').write_text('\n'.join(assertions)+'\n')
print(json.dumps(summary));print('assertions',len(assertions))
