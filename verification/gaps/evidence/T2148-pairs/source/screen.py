from pathlib import Path
import json,re
root=Path(__file__).resolve().parents[1]
a=json.loads((root/'results/native-physical-files.json').read_text())
for label in ['before','after']:
 assert a==json.loads((root/'results'/f'{label}-physical-files.json').read_text())
for p in (root/'results').glob('*.raw'):
 for line in p.read_text().splitlines():
  assert line.split('\t')[0] in {'VERSION','LOAD','BEGIN','STAGE','MESSAGE','TX','END'}, (p,line[:80])
for p in (root/'results').glob('*.stderr'):
 ids={};out=[]
 for line in p.read_text().splitlines():
  assert p.name.startswith('native-'),p
  assert line.startswith('Server log callback is not set -- [client 127.0.0.1] ModSecurity: Warning.'),(p,line[:80])
  assert re.search(r'\[id "214[89](?:01|11|12|15)"\]',line)
  assert '[hostname "127.0.0.1"]' in line
  assert '/tmp/T2148-pairs/fixtures/' in line
  u=re.findall(r'\[unique_id "([^"]+)"\]',line)
  assert len(u)==2 and len(set(u))==1
  uid=u[0]
  if uid not in ids:ids[uid]=f'tx{len(ids)}'
  out.append(line.replace(f'[unique_id "{uid}"]',f'[unique_id "{ids[uid]}"]'))
 if ids:
  assert len(ids)==16,(p,len(ids))
  p.with_suffix('.normalized-stderr').write_text('\n'.join(out)+'\n')
  p.with_suffix('.transaction-map.json').write_text(json.dumps(ids,indent=2)+'\n')
(root/'screening.txt').write_text('Physical snapshots equal; raw stdout vocabulary screened. Rust stderr empty. Native stderr contains only expected synthetic fruit/witness warning logs, allowlisted IDs/loopback/fixture paths. Native unique IDs normalized one-to-one per configuration to ordered fresh transaction indices; raw logs and map retained. No cache/process environment or binaries archived.\n')
print('screened')
