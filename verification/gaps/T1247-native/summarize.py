from pathlib import Path
print('File | elapsed seconds -> positive/baseline | seed wall timestamp')
for p in sorted(Path('.').glob('*-0.*.txt')):
 chunks=p.read_text().split('TX uri=')[1:]
 points=[]
 seedwall=''
 for chunk in chunks:
  line=chunk.splitlines()[0]
  if not seedwall: seedwall=line.split('wall_before=')[1].split()[0]
  elapsed=line.split('elapsed_s=')[1].split()[0]
  pos='apple' if 'MSG 124702 | positive-apple | apple' in chunk else '-'
  base='apple' if 'MSG 124703 | baseline-apple | apple' in chunk else '-'
  points.append(f'{elapsed}:{pos}/{base}')
 print(p.name, ' | ', ', '.join(points), ' | ',seedwall)
