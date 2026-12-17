from pathlib import Path
import json,sys
p=Path(__file__).parent
end=sys.argv[1] if len(sys.argv)>1 else 'before'
def read(file):
 rows=[x.split('\t') for x in file.read_text().splitlines()]
 out={'load':rows[0][1],'messages':{},'phases':{}}
 if out['load']=='reject':out['error']=bytes.fromhex(rows[0][2]).decode();return out
 for r in rows[1:]:
  if r[0]=='MSG':out['messages'].setdefault(r[1],[]).append([int(r[2])]+[bytes.fromhex(x).decode() for x in r[3:]])
  if r[0]=='PHASE':out['phases'][r[1]]=r[2:]
 return out
report=[]
for f in sorted((p/'fixtures').glob('*.conf')):
 n=read(p/'raw-native'/(f.stem+'.tsv'));r=read(p/('raw-'+end)/(f.stem+'.tsv'))
 common=n['load']==r['load']=='accept'
 differing=[i for i in n['messages'] if n['messages'][i]!=r['messages'].get(i)] if common else []
 report.append({'fixture':f.stem,'native':n,'rust':r,'jointly_executed':common,'message_difference_transactions':differing})
(p/f'normalized-{end}.json').write_text(json.dumps(report,indent=2)+'\n')
common=[x for x in report if x['jointly_executed']]
print(f"configs={len(report)} native_accept={sum(x['native']['load']=='accept' for x in report)} rust_accept={sum(x['rust']['load']=='accept' for x in report)} jointly_executed_transactions={len(common)*8} message_difference_transactions={sum(len(x['message_difference_transactions']) for x in common)}")
for x in report:
 print(x['fixture'],x['native']['load'],x['rust']['load'],'differences='+str(x['message_difference_transactions']))
# Explicit fixture expectations, separate from the side-to-side comparator.
expected={'original-only':1,'added-only':1,'both':1,'neither':0,'multi-hit':1,'changed-key':0,'absent':0,'added-duplicate':1}
assertions=[]
for x in report:
 for side in ['native','rust']:
  data=x[side]
  if data['load']!='accept':continue
  for case,msgs in data['messages'].items():
   actual=[m for m in msgs if m[0]==87101]
   if x['fixture'].startswith('args-'):want=int(case in ['added-only','both','multi-hit','changed-key','added-duplicate'])
   elif x['fixture'] in ['scalar-no-update','scalar-changed-label','scalar-absent-label','scalar-count-msg']:want=int(case in ['original-only','both','multi-hit'])
   elif x['fixture']=='scalar-msg-multimatch':want={'both':2,'multi-hit':3}.get(case,expected[case])
   else:want=expected[case]
   assertions.append({'fixture':x['fixture'],'side':side,'transaction':case,'assertion':'matched-message-count','expected':want,'actual':len(actual),'pass':len(actual)==want})
(p/f'assertions-{end}.json').write_text(json.dumps(assertions,indent=2)+'\n')
print('assertions',len(assertions),'failed',sum(not x['pass'] for x in assertions))
