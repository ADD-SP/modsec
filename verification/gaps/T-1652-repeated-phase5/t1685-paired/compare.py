from pathlib import Path
import json,re
p=Path(__file__).parent
rows=[]
for case in ['original','progress','state','body']:
 def parse(file):
  result={}; tx=None
  for s in (p/file).read_text().splitlines():
   if s.startswith('case='): tx=s.split()[0][5:];result[tx]={}
   if s.startswith('call='):
    n=int(s.split()[0][5:]);result[tx][n]=s[s.index(' counter='):]
  return result
 n=parse('native-'+case+'.stdout'); o=parse('after-'+case+'-opt.stdout')
 before=(p/('before-'+case+'-default.stdout')).read_text();after=(p/('after-'+case+'-default.stdout')).read_text()
 assert before==after,(case,'default changed')
 for tx,calls in n.items():
  for i in range(1,4):
   equal=calls[i]==o[tx][i];rows.append(dict(fixture=case,transaction=tx,invocation=i,native=calls[i],rust_opt=o[tx][i],equal=equal));assert equal
  assert o[tx][4]==o[tx][3]
(p/'normalized.json').write_text(json.dumps(rows,indent=2)+'\n')
print(f'{len(rows)} ordered first-three state/message projections agree; all four pre/post default stdout captures identical; Rust fourth final call stable. Native fourth is intentionally NOT compared as equivalent.')
