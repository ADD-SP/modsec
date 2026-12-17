from pathlib import Path
exec((Path('/tmp/probe2308/analyze.py')).read_text().split("print('Paired:'")[0])
checked=0
for who,data in [('native',n),('rust',r)]:
 for (name,mode),c in data.items():
  if c['admission']!='OK':continue
  source=(p/(name+'.conf')).read_bytes()
  marker=b"tag:'tamarillo"
  label=source.split(marker,1)[1]
  label=b'tamarillo' if name.endswith('-closed')else b'tamarillo'+label
  if mode in ['include','memory_include'] and not name.endswith('-closed'):label+=b'\n'
  for m in c['messages']:
   if m[2]!='729202':continue
   assert m[3:]==['1',b'satsuma'.hex(),b'mulberry'.hex(),','.join(t.hex()for t in [b'fig',b'fig',label])],(who,name,mode,m,label)
   checked+=1
print('Checked exact literal tag/msg/logdata bytes on',checked,'cumulative messages')
