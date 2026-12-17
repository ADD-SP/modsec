import json,re,sys,tomllib
from pathlib import Path
r=Path(sys.argv[1]); rows=json.loads((r/'after/comparison.json').read_text())
assert len(rows)==12
for x in rows:
 assert x['message_observation_equal'],x
 assert x['serial_observation_equal'],x
for endpoint in ('before','after'):
 text=(r/endpoint/'rust-public.txt').read_text()
 assert len(re.findall(r'^\S+ (phase[1-4]|logging) Ok\(Continue\)$',text,re.M))==60
 assert len(re.findall(r'^\S+ load accepted$',text,re.M))==11
 source=tomllib.loads((r/f'{endpoint}-source/Cargo.lock').read_text())
 client=tomllib.loads((r/f'clients/{endpoint}/Cargo.lock').read_text())
 def registry(lock):return {(p['name'],p['version'],p.get('source')) for p in lock['package'] if 'source' in p}
 assert registry(source)==registry(client)
 print(endpoint,'source/client registry dependency set equal:',len(registry(source)))
print('PASS: AFTER 12/12 byte-identical normalized Serial records and ordered rule messages; all configurations accepted; 60 Rust lifecycle receipts per endpoint. No independent review claim.')
