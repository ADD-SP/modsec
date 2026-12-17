from pathlib import Path
import json,sys
root=Path(__file__).parent
stage=sys.argv[1];out={};differences=[];equal=total=0
for conf in sorted((root/'inputs').glob('*.conf')):
 records={}
 for engine in ['native','rust']:
  rows=(root/stage/f'{conf.stem}.{engine}.raw').read_text().splitlines();assert rows[0]=='LOAD\taccepted'
  snapshots={}
  for row in rows[1:]:
   a=row.split('\t')
   if a[0]=='PHASE':snapshots[(a[1],int(a[2]))]=[]
   if a[0]=='MSG':snapshots[(a[1],int(a[2]))].append({'index':int(a[3]),'id':int(a[4]),'message':bytes.fromhex(a[5]).decode(),'data':bytes.fromhex(a[6]).decode(),'severity':int(a[7])})
  assert len(snapshots)==36
  records[engine]=snapshots
  (root/stage/f'{conf.stem}.{engine}.normalized.json').write_text(json.dumps([{'case':k[0],'phase':k[1],'messages':v}for k,v in snapshots.items()],indent=2)+'\n')
 for key,n in records['native'].items():
  r=records['rust'][key];total+=1
  if n==r:equal+=1
  else:differences.append({'config':conf.name,'case':key[0],'phase':key[1],'native':n,'rust':r})
 out[conf.stem]={'equal':sum(records['native'][k]==v for k,v in records['rust'].items()),'total':36}
(root/stage/'differences.json').write_text(json.dumps(differences,indent=2)+'\n')
(root/stage/'summary.json').write_text(json.dumps({'equal':equal,'total':total,'configs':out},indent=2)+'\n')
print(json.dumps({'equal':equal,'total':total,'configs':out}))
