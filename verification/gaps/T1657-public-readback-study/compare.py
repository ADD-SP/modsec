from pathlib import Path
p=Path(__file__).parent
def parse(name):
 out={};key=''
 for l in (p/(name+'.stdout')).read_text().splitlines():
  if l.startswith('case='):key=l[5:];out[key]=[]
  if l.startswith('message='):out[key].append(l)
 return out
n,r=parse('native'),parse('rust')
for k,v in n.items():
 print(k,'native_msgs',len(v),'rust_msgs',len(r.get(k,[])),'equal',v==r.get(k))
 print(' native values:',[(int(l.split()[0][8:]),bytes.fromhex(l.split('data=')[1]).decode()) for l in v if int(l.split()[0][8:])%10==0])
 if v!=r.get(k):
  print('native-only', sorted(set(v)-set(r.get(k,[]))))
  print('rust-only', sorted(set(r.get(k,[]))-set(v)))
