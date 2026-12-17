from pathlib import Path
p=Path(__file__).parent
for sub in ['', 'phase2']:
 for side in ['native','rust']:
  print(f'CONFIG={sub or "body_off"} SIDE={side}')
  tx=''
  for line in (p/sub/f'{side}.raw').read_text().splitlines():
   f=line.split('\t')
   if f[0]=='TX': tx=f'{f[1]}:{f[2]}'
   elif f[0]=='HEADER_MSG' and f[1]=='207902': print(tx+'\t'+f[3])
