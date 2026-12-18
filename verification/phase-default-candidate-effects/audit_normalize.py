from pathlib import Path
import json,re
p=Path(__file__).parent/'results';o=p/'normalized'
summary={}
for nf in sorted(p.glob('*.native.audit')):
 name=nf.name[:-13];native=nf.read_text();rf=p/f'{name}.rust.tx1.audit'
 def rows(s):
  out=[]
  for l in s.splitlines():
   if not l.startswith('ModSecurity:'):continue
   fields={}
   for k,v in re.findall(r'\[([a-z_]+) "([^"]*)"\]',l):fields.setdefault(k,[]).append(v)
   # Identity/origin/reference evidence is preserved separately, not asserted equivalent.
   out.append({'kind':'disruptive' if 'Access denied with code' in l else 'warning','semantic':{k:v for k,v in fields.items() if k in ['id','rev','msg','data','severity','ver','maturity','accuracy','tag','uri']},'native_detail':{k:v for k,v in fields.items() if k not in ['id','rev','msg','data','severity','ver','maturity','accuracy','tag','uri']},'rendered_prefix':l.split(' [file')[0]})
  return out
 a=rows(native);(o/f'{name}.native.audit.json').write_text(json.dumps({'tx_index':1,'messages':a},indent=2)+'\n')
 if rf.exists():
  b=rows(rf.read_text());(o/f'{name}.rust.audit.json').write_text(json.dumps({'tx_index':1,'messages':b},indent=2)+'\n');summary[name]={'native_count':len(a),'rust_count':len(b),'semantic_differences':[{'occurrence':i,'native':x['semantic'],'rust':y['semantic']}for i,(x,y)in enumerate(zip(a,b)) if (x['kind'],x['semantic'])!=(y['kind'],y['semantic'])]}
 else:summary[name]={'native_count':len(a),'rust_serialization':'not available; see RUST_AUDIT_SERIALIZE raw row, structured retained/finalized facts remain available'}
(o/'audit-summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary,indent=2))
