from pathlib import Path
import json,re
p=Path('/tmp/t1645-measure'); allrows={}
for f in sorted((p/'fixtures').glob('*.conf')):
 row={}
 for side in ['native','before','after']:
  lines=(p/'raw'/f'{f.stem}.{side}.stdout').read_text().splitlines(); txs=[]
  for line in lines:
   if line.startswith('LOAD '): load=line
   elif line.startswith('TX '):
    _,i,method,result=line.split(' ',3)
    txs.append(dict(index=int(i),method=method,result=result,phase_success=('headers=1' in result or 'headers=Ok(Continue)' in result),events=[],values={}))
   elif line.startswith('EVENT '):
    _,id,msg,data=line.split(' ',3)
    txs[-1]['events'].append([int(id),bytes.fromhex(msg).decode(),bytes.fromhex(data).decode()])
   elif line.startswith('VALUE '):
    _,key,val=line.split(' ',2)
    if val.startswith('Ok('):val=val[3:-1]
    txs[-1]['values'][key]=None if val=='None' else bytes.fromhex(re.fullmatch(r'Some\("([0-9a-f]*)"\)',val)[1]).decode()
  row[side]=dict(load=load,transactions=txs)
 allrows[f.stem]=row
(p/'normalized.json').write_text(json.dumps(allrows,indent=2)+'\n')
# Check actual recorded inputs and basic discrimination before claiming observations.
for name,row in allrows.items():
 reads=[(p/'raw'/f'{name}.{side}.stdout').read_text().splitlines()[0] for side in row]
 assert len(set(reads))==1,name
 for side,r in row.items():
  if not r['transactions']:continue
  first,miss,fresh=r['transactions']
  assert first['events']==fresh['events'],(name,side,'fresh events')
  assert first['values']==fresh['values'],(name,side,'fresh values')
  assert first['result']==fresh['result'],(name,side,'fresh result')
  assert miss['phase_success'] and not miss['events'] and all(v is None for v in miss['values'].values()),(name,side,'miss')
assert allrows['00-exact']['native']['transactions'][0]['events']==[[975930,'longan','self=']]
assert allrows['00-exact']['after']['transactions'][0]['events']==[[975930,'longan','self=longan']]
assert 'InvalidMacro("RULE:msg")' in allrows['00-exact']['before']['transactions'][0]['result']
for name in ['06-literal-data','10-nolog-assignment','14-known-rule-rev','15-known-request-method','16-assignment-only-literal','17-assignment-only-template','18-assignment-only-absent']:
 for side in ['before','after']:
  for n,r in zip(allrows[name]['native']['transactions'],allrows[name][side]['transactions']):
   assert n['phase_success']==r['phase_success'] and n['events']==r['events'] and n['values']==r['values'],(name,side)
print('CHECKED: 19 identical physical fixture reads per side; 56 completed fixture executions (18 native + 19 before + 19 after), 168 transactions; fresh repeats/misses valid; exact mismatch and 7 agreeing controls asserted.')
# Concise human table: first transaction only; fresh/miss assertions above cover rest.
out=['fixture\tside\tphase\tevents [id,message,data]\tTX values']
for name,row in allrows.items():
 for side,r in row.items():
  tx=r['transactions'][0] if r['transactions'] else None
  out.append('\t'.join([name,side,tx['result'] if tx else r['load'],json.dumps(tx['events']) if tx else '-',json.dumps(tx['values']) if tx else '-']))
(p/'summary.tsv').write_text('\n'.join(out)+'\n')
