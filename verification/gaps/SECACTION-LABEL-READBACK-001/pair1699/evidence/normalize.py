import json,re
from pathlib import Path
R=Path(__file__).resolve().parent
N=R/'native-baseline'
common=['label','effect','meta','sourceid','order','readback']
def parse(path):
 s=path.read_text();out={'load':not ('LOAD rejected' in s or 'LOAD -1' in s),'transactions':[]}
 tx=call=None
 for line in s.splitlines():
  if line.startswith('FRESH retained='):
   tx={'fresh_retained':int(line.split('=')[1]),'fresh_vars':{},'calls':[]};out['transactions'].append(tx)
  elif line.startswith('FRESHVAR '):
   _,key,state,*val=line.split(' ',3)
   if key in common:tx['fresh_vars'][key]=json.loads(val[0]) if state=='present' else None
  elif line.startswith('CALL ') and line.endswith(' BEGIN'):
   call={'retained':[],'vars':{}};tx['calls'].append(call)
  elif line.startswith('RETURN '):call['return']=line[7:]
  elif line.startswith('RETAINED '):
   m=re.fullmatch(r'RETAINED (\d+) id=(\d+) msg=("(?:\\.|[^"\\])*") data=("(?:\\.|[^"\\])*")',line)
   if not m:raise ValueError(line)
   call['retained'].append([int(m[1]),int(m[2]),json.loads(m[3]),json.loads(m[4])])
  elif line.startswith('TXVAR '):
   _,key,state,*val=line.split(' ',3)
   if key in common:call['vars'][key]=json.loads(val[0]) if state=='present' else None
 return out
allrows={};summaries=[]
for path in sorted((R/'raw-current').glob('*.txt')):
 name=path.stem;np=R/'raw-native'/path.name
 if not np.exists():np=N/'raw'/path.name
 if not np.exists():continue
 row={k:parse(p) for k,p in [('native',np),('current',path),('prior',R/'raw-prior'/path.name)] if p.exists()}
 allrows[name]=row
 if len(row)<3:continue
 accepted=all(v['load'] for v in row.values())
 if not accepted:summaries.append([name,'load-only',str([v['load'] for v in row.values()])]);continue
 native=row['native']['transactions'][0]['calls'][0];current=row['current']['transactions'][0]['calls'][0];prior=row['prior']['transactions'][0]['calls'][0]
 summaries.append([name,'accepted',str(native['retained']==current['retained']),str(native['vars']==current['vars']),str(native['retained']==prior['retained']),str(native['vars']==prior['vars'])])
(R/'normalized.json').write_text(json.dumps(allrows,indent=2)+'\n')
(R/'comparison.tsv').write_text('case\tload\tcurrent_first_events_equal\tcurrent_first_vars_equal\tprior_first_events_equal\tprior_first_vars_equal\n'+'\n'.join('\t'.join(x) for x in summaries)+'\n')
print('cases',len(allrows),'accepted',sum(x[1]=='accepted' for x in summaries))
from collections import Counter
print(Counter(tuple(x[1:]) for x in summaries))
