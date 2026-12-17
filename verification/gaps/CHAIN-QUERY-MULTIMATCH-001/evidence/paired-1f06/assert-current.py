import json,pathlib
p=pathlib.Path(__file__).resolve().parent
rows=json.loads((p/'comparison.json').read_text())
starter=[r for r in rows if not r['fixture'].startswith('interior_')]
interior=[r for r in rows if r['fixture'].startswith('interior_')]
assert len(rows)==198 and len(starter)==90 and all(r['equal_after'] for r in starter)
assert all(r['adapter_assertions'] for r in rows)
assert not any(r['equal_before'] and not r['equal_after'] for r in rows)
raw=p/'evidence/raw'
native=list(raw.glob('native-*.tsv'))
assert len(native)==11
for f in native: assert f.read_bytes()==(p/'reference-native'/f.name).read_bytes()
print('PASS starter ordered observations 90/90; adapter assertions 198/198; no formerly agreeing row regressed')
print('PASS native raw TSV byte-identical to original archived native: 11/11')
print('OPEN interior disagreements',sum(not r['equal_after'] for r in interior),'/',len(interior))
r=next(r for r in interior if r['fixture']=='interior_chain' and r['native']['index']==1)
for side in ['native','before','production_after']:
 print('INTERIOR OPEN Guava gate=open',side,[(m['id'],m['message'],m['logdata']) for m in r[side]['messages']])
