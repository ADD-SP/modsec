from pathlib import Path
import hashlib,json,runpy
p=Path(__file__).parent
ns=runpy.run_path(str(p/'compare-after.py'))
n,_=ns['parse']('original-native.raw');r,rr=ns['parse']('original-after.raw')
assert len(n)==len(r)==18 and n==r
assert {x[-1] for x in rr}=={'Continue'}
for k,rows in r.items():
 if k[1]=='empty': assert all(x[0]=='TX' and x[2]=='-' for x in rows)
 else:
  tx={x[1]:bytes.fromhex(x[2]).decode() if x[2]!='-' else None for x in rows if x[0]=='TX'}
  assert tx['p1s9']=='nectarine' and tx['p1s9n']=='RESPONSE_HEADERS:X-Basket'
  assert [bytes.fromhex(x[4]).decode() for x in rows if x[0]=='MSG']==['RESPONSE_HEADERS:X-Basket=nectarine']
(p/'original-after-comparison.json').write_text(json.dumps({'snapshots':18,'equal':18,'different':0,'records':[{'key':k,'rows':v} for k,v in r.items()]},indent=2)+'\n')
for f,h in json.loads((p/'input-hashes.json').read_text()).items():
 assert hashlib.sha256((p/f).read_bytes()).hexdigest()==h, f
(p/'original-after-summary.txt').write_text('18/18 original snapshots equal; ordered MSG/TX, actual nectarine logdata, TX values, fresh absence PASS. All archived input hashes verified unchanged.\n')
print('Original reduced and archived input hash assertions PASS')
