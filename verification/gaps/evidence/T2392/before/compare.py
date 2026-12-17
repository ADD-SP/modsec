from pathlib import Path
import json
p=Path(__file__).parent
def parse(name):
 d={};returns=[]
 for line in (p/name).read_text().splitlines():
  a=line.split('\t')
  if a[0] in ('MSG','TX'):
   k=tuple(a[1:5]);d.setdefault(k,[]).append(a[0:1]+a[5:])
  elif a[0]=='RETURN':returns.append(a)
 return d,returns
n,nr=parse('native.raw');r,rr=parse('before.raw')
assert len(n)==len(r)==216
assert {x[-1] for x in nr}=={'1'}
assert {x[-1] for x in rr}=={'Continue'}
diff=[{'key':k,'native':n[k],'rust':r[k]} for k in n if n[k]!=r[k]]
(p/'before-comparison.json').write_text(json.dumps({'snapshots':len(n),'equal':len(n)-len(diff),'different':len(diff),'differences':diff},indent=2)+'\n')
for label,d in [('native',n),('rust',r)]:
 out=[]
 for k,rows in d.items():
  def decode(s):
   if s=='-':return '<absent>'
   return bytes.fromhex(s).decode()
  vals=[]
  for row in rows:
   if row[0]=='TX': vals.append(row[1]+':'+decode(row[2]))
   else: vals.append('message '+row[2]+' '+decode(row[3])+' '+decode(row[4])+' tags='+','.join(decode(t) for t in row[5].split(',')))
  out.append({'key':k,'observations':vals})
 (p/(label+'-before-normalized.json')).write_text(json.dumps(out,indent=2)+'\n')
print('snapshots',len(n),'equal',len(n)-len(diff),'different',len(diff))
for conf in ['public','anchored','literal','predicate']:
 for case in ['mixed','reverse','alter-other','same-spelling','changed-last','empty']:
  def tx(d):return [v for v in d[(conf,case,'0','1')] if v[0]=='TX']
  print(conf,case,[(x[1],'-' if x[2]=='-' else bytes.fromhex(x[2]).decode()) for x in tx(n)],'same=',tx(n)==tx(r))
# Assertions independent of engine-internal order:
for d in [n,r]:
 for conf in ['public','anchored','literal','predicate']:
  for rep in range(3):
   for phase in range(1,4):
    rows=d[(conf,'empty',str(rep),str(phase))]
    assert all(x[0]=='TX' and x[2]=='-' for x in rows)
 for conf in ['public','anchored','literal','predicate']:
  for case in ['mixed','reverse','alter-other','same-spelling','changed-last','empty']:
   ref=d[(conf,case,'0','1')]
   assert all(d[(conf,case,str(rep),str(phase))]==ref for rep in range(3) for phase in range(1,4))
assert n[('public','mixed','0','1')]!=r[('public','mixed','0','1')]
assert all(n[k]==r[k] for k in n if k[0] in ('anchored','literal','predicate'))
print('determinism, fresh absence, original mismatch and narrow/literal/predicate equality assertions PASS')
