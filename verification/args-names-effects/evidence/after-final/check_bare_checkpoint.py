from pathlib import Path
import json
p=Path(__file__).resolve().parent
for conf in ['duplicate','literal','peach-bare','peach-literal','lychee-bare','lychee-literal','peach-plain']:
 assert (p/f'{conf}.native-after2.raw').read_bytes()==(p/f'{conf}.native-before.raw').read_bytes(),conf
for suffix in ['before','after','after2']:
 assert (p/f'{suffix}.inputs-before.sha256').read_bytes()==(p/f'{suffix}.inputs-after.sha256').read_bytes()
assert (p/'before.inputs-before.sha256').read_bytes()==(p/'after2.inputs-before.sha256').read_bytes()
for conf in ['duplicate','peach-bare','lychee-bare','peach-plain']:
 d=json.loads((p/f'{conf}.after2.normalized.json').read_text())
 assert d['native']==d['rust'],conf
for conf in ['literal','peach-literal','lychee-literal']:
 assert (p/f'{conf}.rust-after2.raw').read_bytes()==(p/f'{conf}.rust-before.raw').read_bytes(),conf
print('PASS: input continuity, native stability, all bare/no-transform records equal, literals unchanged.')
