import sys,json,re
from pathlib import Path
r=Path(sys.argv[1]); p=r/'before'; rows=json.loads((p/'comparison.json').read_text());assert len(rows)==12
for x in rows:
 assert x['message_observation_equal'],x
 if x['transaction']=='neither-0': assert x['serial_observation_equal'],x
 else: assert 'UnsupportedSection(' in x['rust_receipt'],x
 name=x['transaction'].rsplit('-',1)[0]
 expected=['A','Z'] if name in ('empty','absent','neither') or x['transaction']=='both-1' else ['A']+(['C'] if name!='response' else [])+(['E'] if name!='request' else [])+['Z']
 assert x['native_parts']==expected,(x,expected)
for name in ('both','off','reqoff','rspoff','canonical'):
 b=(p/f'native-{name}.normalized').read_bytes();assert b'---C--\napple pear\n\n' in b;assert b'---E--\nmango plum\n\n\n' in b
b=(p/'native-partial.normalized').read_bytes();assert b'---C--\napple\n\n' in b;assert b'---E--\nmango\n\n\n' in b
rust=(p/'rust-public.txt').read_text();native=(p/'native-public.txt').read_text()
assert len(re.findall(r'^\S+ (phase[1-4]|logging) Ok\(Continue\)$',rust,re.M))==60
assert len(re.findall(r'^\S+ (phase[1-4]|logging) 1$',native,re.M))==60
print('PASS: 12 transaction observations; 60 lifecycle receipts per side; message order; native selections/body framing; BEFORE expected unsupported contracts; AZ equality. These assertions do NOT assert C/E compatibility.')
