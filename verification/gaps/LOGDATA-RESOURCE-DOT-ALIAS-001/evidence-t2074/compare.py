from pathlib import Path
import json,tomllib
def parse(p):
 load=None; tx=None; phase=None; out={'load':None,'transactions':[]}
 for l in p.read_text().splitlines():
  if l.startswith('LOAD '): out['load']=l
  if l.startswith('TX '):
   tx={'n':int(l[3:]),'phases':[]};out['transactions'].append(tx)
  if l.startswith('PHASE '):
   phase={'phase':int(l.split()[1]),'return':l.split(' RETURN ',1)[1],'messages':[]};tx['phases'].append(phase)
  if l.startswith('MSG '): phase['messages'].append(l[4:].split('|'))
 return out
names=[p.stem for p in sorted(Path('fixtures').glob('*.conf'))]
allout={n:{e:parse(Path(f'raw/{e}-{n}.txt')) for e in ['native','rust-before','rust-after']} for n in names}
Path('normalized.json').write_text(json.dumps(allout,indent=2)+'\n')
equal=['colon','dot','mixed','states','fresh-keys','empty','same-action','control-builtin','control-tx','control-ip','control-unstored']
snapshots=0
for n in equal:
 a,b=allout[n]['native'],allout[n]['rust-after']
 assert len(a['transactions'])==len(b['transactions'])==3,n
 for ta,tb in zip(a['transactions'],b['transactions']):
  assert len(ta['phases'])==len(tb['phases'])==5,n
  for pa,pb in zip(ta['phases'],tb['phases']):
   assert pa['return']=='1' and pb['return']=='Ok(Continue)',n
   assert pa['messages']==pb['messages'],(n,ta['n'],pa['phase'])
   snapshots+=1
for n in ['colon','control-builtin','control-tx','control-ip','control-unknown','count','dynamic','dynamic-header','control-dotted','control-malformed','control-empty-member']:
 assert allout[n]['rust-before']==allout[n]['rust-after'],n
# Check client dependency versions against each product lock, not just build exit.
for side in ['before','after']:
 base=tomllib.loads(Path(f'/tmp/dot-{side}/Cargo.lock').read_text())
 client=tomllib.loads(Path(f'consumer-{side}/Cargo.lock').read_text())
 b={(p['name'],p['version'],p.get('source')) for p in base['package']}
 extras={(p['name'],p['version'],p.get('source')) for p in client['package']} - b
 assert extras=={(f'dot-client-{side}','0.0.0',None)},extras
print(f'PASS: {len(equal)} configurations, 33 paired transactions, {snapshots} exact ordered message snapshots; phase returns checked.')
print('PASS: 11 existing-behavior controls unchanged before/after; consumer dependency versions match each locked product.')
for n in names:
 print(n, ' | '.join(f"{e}: "+o['load']+('; '+o['transactions'][0]['phases'][0]['return'] if o['transactions'] else '') for e,o in allout[n].items()))
