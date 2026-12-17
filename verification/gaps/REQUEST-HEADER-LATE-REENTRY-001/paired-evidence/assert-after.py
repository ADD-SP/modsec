from pathlib import Path
import json
p=Path(__file__).resolve().parent
cs=json.loads((p/'after-comparison.json').read_text())
opt=[x for x in cs if x['scheme']=='rust-opt']
assert all(x['messages_equal'] for x in opt)
b=json.loads((p/'before-normalized.json').read_text());a=json.loads((p/'after-normalized.json').read_text())
# Unmodified default client and deterministic explicit message records are unchanged.
for key in a:
 if key.startswith(('native-','rust-default-')):assert a[key]==b[key],key
# Public TX accessor supplements native rule-message logdata witnesses.
for schedule,count in [('normal',1),('early',1),('late',2),('twice',3)]:
 s=(p/'raw/after'/f'rust-opt-counter-{schedule}.txt').read_text()
 for tx in ['quince-P.81','quince-F.84']:
  assert f'COUNTER|{tx}|Ok(Some([{48+count}]))' in s,(schedule,tx,s[-250:])
print(f'AFTER: {len(opt)} opt-in cumulative message snapshots equal; all native/default explicit records unchanged from BEFORE; counter witnesses passed')
