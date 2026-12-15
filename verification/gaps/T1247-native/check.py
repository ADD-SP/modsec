from pathlib import Path
files=sorted(Path('.').glob('*-0.*.txt'))
assert len(files)==16
for p in files:
 text=p.read_text(); chunks=text.split('TX uri=')[1:]
 assert len(chunks)==7,(p,len(chunks))
 for i,chunk in enumerate(chunks):
  line=chunk.splitlines()[0]
  assert 'connection=1 uri_ret=1 headers=1' in line,(p,i)
  assert 'MSG 124703 | baseline-apple | apple' in chunk,(p,i)
  expected=not ('lower' in p.name and i>=3)
  assert ('MSG 124702 | positive-apple | apple' in chunk)==expected,(p,i)
print('16 runs, 112 transaction observations: return values and both marker outcomes match report. Native-only row consistency check, not Rust parity.')
