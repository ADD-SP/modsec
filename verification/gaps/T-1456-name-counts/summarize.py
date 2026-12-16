from pathlib import Path
p=Path('/tmp/namecounts')
out=[]
for f in sorted((p/'results').glob('*.txt')):
 out.append(f.name)
 stage=''
 for l in f.read_text().splitlines():
  if l.startswith(('load ','case ')):out.append(l)
  if l.startswith('retained '):stage=l.split()[1]
  if stage=='p2' and l.startswith('message '):out.append(l)
out='\n'.join(out)+'\n'
(p/'summary.txt').write_text(out)
print(out)
