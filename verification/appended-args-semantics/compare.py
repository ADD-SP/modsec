import sys
from pathlib import Path
PREFIX=('LOAD|','TX|','CALL|','KEEP|','TXREAD|','IDENTITY|','META|')
def observations(s):
 lines=[l for l in s.splitlines() if l.startswith(PREFIX)]
 # Metadata is emitted interleaved only by native client.
 return ([l for l in lines if not l.startswith('META|')], [l for l in lines if l.startswith('META|')])
def main(path, fixed=False):
 files=sorted(Path(path).glob('*.native.out'))
 assert len(files)==48,len(files)
 bad=[]
 for f in files:
  if fixed and '-count-' in f.name:
   print('HELD admission gap:', f.name)
   continue
  a=observations(f.read_text()); b=observations(f.with_name(f.name.replace('.native.', '.rust.')).read_text())
  if a!=b:
   bad.append(f.name)
   print(f.name)
   for x,y in zip(a[0],b[0]):
    if x!=y: print(' N',x,'\n R',y); break
 print(f'{len(files) - (12 if fixed else 0)} compared files; {12 if fixed else 0} HELD admission files; {len(bad)} differences')
 return bool(bad)
if __name__=='__main__':
 assert observations('CALL|1|a|b')!=observations('CALL|1|a|c')
 assert observations('TXREAD|last|a')!=observations('')
 sys.exit(main(sys.argv[1], '--fixed' in sys.argv[2:]))
