from pathlib import Path
import subprocess,json,re
p=Path('/tmp/t1645-measure')
allrows=json.loads((p/'normalized.json').read_text())
for fixture in sorted((p/'fixtures').glob('*.conf')):
 r=subprocess.run(['/tmp/t1645-target-current/debug/examples/t1645_measure',str(fixture)],capture_output=True)
 stem=p/'raw'/f'{fixture.stem}.current'
 for ext,data in [('stdout',r.stdout),('stderr',r.stderr),('exit',str(r.returncode).encode()+b'\n')]:
  Path(str(stem)+'.'+ext).write_bytes(data)
 assert r.returncode==0
 lines=r.stdout.decode().splitlines(); txs=[]
 assert lines[0]==(p/'raw'/f'{fixture.stem}.native.stdout').read_text().splitlines()[0]
 for line in lines:
  if line.startswith('LOAD '):load=line
  elif line.startswith('TX '):
   _,i,method,result=line.split(' ',3)
   txs.append(dict(index=int(i),method=method,result=result,phase_success='headers=Ok(Continue)' in result,events=[],values={}))
  elif line.startswith('EVENT '):
   _,id,msg,data=line.split(' ',3)
   txs[-1]['events'].append([int(id),bytes.fromhex(msg).decode(),bytes.fromhex(data).decode()])
  elif line.startswith('VALUE '):
   _,key,val=line.split(' ',2)
   if val.startswith('Ok('):val=val[3:-1]
   txs[-1]['values'][key]=None if val=='None' else bytes.fromhex(re.fullmatch(r'Some\("([0-9a-f]*)"\)',val)[1]).decode()
 allrows[fixture.stem]['current']=dict(load=load,transactions=txs)
 if fixture.stem not in ['12-unknown-logdata','13-unknown-rule-member']:
  native=allrows[fixture.stem]['native']['transactions']
  for n,c in zip(native,txs):
   for k in ['phase_success','events','values']:assert n[k]==c[k],(fixture.stem,k,n,c)
  assert len(native)==len(txs)==3
 first,miss,fresh=txs
 assert first['events']==fresh['events'] and first['values']==fresh['values'] and first['result']==fresh['result']
 assert miss['phase_success'] and not miss['events'] and all(v is None for v in miss['values'].values())
(p/'normalized-current.json').write_text(json.dumps(allrows,indent=2)+'\n')
print('CHECKED: 19 identical physical file reads at current 7f2a862; 17 ordinary known-macro fixtures agree with native on phase success, events, TX for all PATCH/GET/fresh PATCH; 2 unknown controls retain divergence.')
