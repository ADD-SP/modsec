from pathlib import Path
import json
p=Path(__file__).resolve().parent
confs=['duplicate','literal','peach-bare','peach-literal','lychee-bare','lychee-literal','peach-plain']
for conf in confs:
 b=json.loads((p/f'{conf}.before.normalized.json').read_text())
 a=json.loads((p/f'{conf}.after.normalized.json').read_text())
 assert b==a,conf
 for engine in ['native','rust']:
  assert (p/f'{conf}.{engine}-before.raw').read_bytes()==(p/f'{conf}.{engine}-after.raw').read_bytes(),(conf,engine)
assert (p/'before.inputs-before.sha256').read_bytes()==(p/'after.inputs-before.sha256').read_bytes()==(p/'after.inputs-after.sha256').read_bytes()
print('PASS: all 14 raw ordered engine records byte-identical BEFORE/AFTER; normalized records identical; all input bytes unchanged.')
print('NOT parity: full post-fix assertion failed at Rust bare 229202 count1 vs native3; no-transform control agrees.')
