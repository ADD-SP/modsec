import json,sys
from pathlib import Path
root=Path(__file__).parent
label=sys.argv[1]
def read(path,native=False):
 records={};current=None
 for line in path.read_text().splitlines():
  fields=line.split('\t')
  if fields[0]=='LOAD':
   load=(int(fields[1])>=0) if native else fields[1]=='OK'
  elif fields[0]=='TX':
   current=fields[1]
   phase_ok=fields[2:5]==['1','1','1'] if native else fields[2:4]==['Ok(Continue)','Ok(Continue)']
   records[current]={'phases_completed':phase_ok,'message_count':int(fields[-1]),'messages':[]}
  elif fields[0]=='MSG':records[current]['messages'].append(fields[1:])
 return {'load_accepted':load,'transactions':records}
report={'rust_endpoint':label,'configs':{},'equal':0,'different':0,'completed':0}
for f in sorted((root/'fixtures').glob('*.conf')):
 k=f.stem;n=read(root/'results'/f'native-{k}.raw',True);r=read(root/'results'/f'{label}-{k}.raw')
 report['configs'][k]={'native':n,'rust':r,'differences':[]}
 for tx in n['transactions']:
  report['completed']+=1
  if n['transactions'][tx]==r['transactions'][tx]:report['equal']+=1
  else:
   report['different']+=1
   report['configs'][k]['differences'].append(tx)
(root/'results'/f'{label}-comparison.json').write_text(json.dumps(report,indent=2)+'\n')
print({k:report[k] for k in ['rust_endpoint','equal','different','completed']})
for k,v in report['configs'].items():
 if v['differences']: print(k,','.join(v['differences']))
