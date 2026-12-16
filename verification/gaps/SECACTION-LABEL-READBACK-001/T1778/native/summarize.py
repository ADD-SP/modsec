import json
from pathlib import Path
out={}; cur=None; tx=None
for line in Path('/tmp/t1778-native/raw.stdout').read_text().splitlines():
 s=line.split('\t'); k=s[0]
 if k=='file': cur={'bytes_hex':s[2],'transactions':[]};out[Path(s[1]).name]=cur
 elif k=='load':cur['load']=int(s[1]);cur['error_hex']=s[2]
 elif k=='begin':tx={'index':int(s[1]),'fruit':s[2],'callback':[],'retained':[],'tx':[],'phase':[]};cur['transactions'].append(tx)
 elif k in ['callback','retained']:tx[k].append([int(s[1]),bytes.fromhex(s[2]).decode(),bytes.fromhex(s[3]).decode()])
 elif k=='tx':tx['tx'].append(s[1:])
 elif k=='phase':tx['phase'].append(s[1:])
Path('/tmp/t1778-native/results.json').write_text(json.dumps(out,indent=2)+'\n')
for n in ['default-after-nolog-p1-inherit.conf','default-before-nolog-p1-inherit-ordinary.conf','default-after-log-p1-inherit-ordinary.conf','default-after-nolog-p1-log-ordinary.conf','default-after-log-p1-nolog-ordinary.conf','default-after-nolog-p2-inherit-ordinary.conf','default-after-nolog-p1-inherit-empty.conf','default-after-log-p1-inherit-empty.conf','unrelated-default.conf','duplicate-default.conf','duplicate-id.conf','literal-empty.conf']:
 c=out[n];print(n,'load',c['load']);
 if c['transactions']: print('  source by txn', [[e for e in t['retained'] if e[0]==973301] for t in c['transactions']]);print('  first',c['transactions'][0]['retained'])
for n,c in out.items():
 for t in c['transactions']:
  assert t['retained']==t['callback'],n
  assert all(x[1]=='1' for x in t['phase']),n
  assert all(x[2]=='missing' for x in t['tx'] if x[0]=='fresh'),n
 if c['transactions']:
  a,b=c['transactions'][0],c['transactions'][3]
  for k in ['callback','retained','tx','phase']:assert a[k]==b[k],(n,k)
print('files',len(out),'accepted',sum(c['load']>=0 for c in out.values()),'transactions',sum(len(c['transactions']) for c in out.values()))
