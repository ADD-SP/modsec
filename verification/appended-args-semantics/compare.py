import sys
from pathlib import Path
PREFIX=('LOAD|','TX|','CALL|','KEEP|','TXREAD|','IDENTITY|','META|')
def observations(s):
 lines=[l for l in s.splitlines() if l.startswith(PREFIX)]
 # Metadata is emitted interleaved only by native client.
 return ([l for l in lines if not l.startswith('META|')], [l for l in lines if l.startswith('META|')])
def valid_phases(s, native):
 if 'LOAD|OK' not in s.splitlines():
  return True
 lines=s.splitlines()
 transactions=sum(line.startswith('TX|') for line in lines)
 phases=('P1RET|1', 'P2RET|1', 'INTERVENTION|0|0|0') if native else ('P1|Ok(Continue)', 'P2|Ok(Continue)')
 return transactions > 0 and all(lines.count(line)==transactions for line in phases)
def main(path, fixed=False):
 files=sorted(Path(path).glob('*.native.out'))
 assert len(files)==48,len(files)
 bad=[]
 for f in files:
  if fixed and '-count-' in f.name:
   print('HELD admission gap:', f.name)
   continue
  native=f.read_text(); rust=f.with_name(f.name.replace('.native.', '.rust.')).read_text()
  a=observations(native); b=observations(rust)
  if a!=b or not valid_phases(native, True) or not valid_phases(rust, False):
   bad.append(f.name)
   print(f.name)
   for x,y in zip(a[0],b[0]):
    if x!=y: print(' N',x,'\n R',y); break
 print(f'{len(files) - (12 if fixed else 0)} compared files; {12 if fixed else 0} HELD admission files; {len(bad)} differences')
 return bool(bad)
if __name__=='__main__':
 assert observations('CALL|1|a|b')!=observations('CALL|1|a|c')
 assert observations('TXREAD|last|a')!=observations('')
 assert valid_phases('LOAD|OK\nTX|0|/\nP1RET|1\nP2RET|1\nINTERVENTION|0|0|0', True)
 assert not valid_phases('LOAD|OK\nTX|0|/\nP1RET|0', True)
 sys.exit(main(sys.argv[1], '--fixed' in sys.argv[2:]))
