from pathlib import Path
p=Path(__file__).resolve().parent
out=[]
for side in ['request','response']:
 for t in ['none','lowercase']:
  f=p/f'{side}-{t}.raw'
  lines=f.read_text().splitlines()
  assert lines[0]=='VERSION ModSecurity v3.0.17 (Linux)'
  assert lines[1]=='LOAD 5 ERROR '
  assert sum(l.startswith('CASE ') for l in lines)==14
  assert not any(l.startswith('LOG 7103 ') for l in lines)
  assert sum(l.startswith('LOG 7102 ') for l in lines)==14
  assert sum(l.startswith('LOG 7104 ') for l in lines)==14
  for l in lines:
   if l.startswith('CASE '):case=l[5:]
   if l.startswith('LOG 7101 '):out.append(f'{f.name}\t{case}\t{l}')
for name in ['response','lower','request','request-lower']:
 lines=(p/f'original-{name}.conf.raw').read_text().splitlines()
 assert 'load=10' in lines
 assert sum(l.startswith('case=') for l in lines)==10
 for l in lines:
  if l.startswith('case='):case=l[5:]
  if case=='interleaved' and l.startswith('message=976402:'):out.append(f'original-{name}\t{case}\t{l}')
(p/'summary.tsv').write_text('\n'.join(out)+'\n')
print('Validated native run structure: 56 expanded transactions + 40 original transactions; no Rust compatibility judgment.')
