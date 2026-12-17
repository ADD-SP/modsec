from pathlib import Path
import json
p=Path(__file__).resolve().parent
configs=['duplicate','literal','peach-bare','peach-literal','lychee-bare','lychee-literal','peach-plain']
assert (p/'after3.inputs-before.sha256').read_bytes()==(p/'before.inputs-before.sha256').read_bytes()==(p/'after3.inputs-after.sha256').read_bytes()
for c in configs:
 assert (p/f'{c}.native-after3.raw').read_bytes()==(p/f'{c}.native-before.raw').read_bytes(),c
 d=json.loads((p/f'{c}.after3.normalized.json').read_text())
 if c in ['peach-literal','lychee-literal']:
  # All retained matching messages agree; only later-TX effects still differ.
  effect_ids={229202,229212,229222,229232,229242,229252}
  filt=lambda rs:[r for r in rs if r['id'] not in effect_ids]
  assert filt(d['native'])==filt(d['rust']),c
  assert d['native']!=d['rust'],c
 else:
  assert d['native']==d['rust'],c
print('PASS input byte continuity; all native raw stable; public examples and bare/plain parity; all literal retained-message context parity. Literal effects remain unequal (not waived).')
