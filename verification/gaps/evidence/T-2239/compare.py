from pathlib import Path
import json,sys
p=Path(__file__).parent
label=sys.argv[1] if len(sys.argv)>1 else 'before'
def records(name):
 rows=[]
 for line in (p/f'raw/{name}.tsv').read_text().splitlines():
  f=line.split('\t');
  if f[0]=='RETURN':
   if f[-1] in ['1','Ok(Continue)']:f[-1]='COMPLETE'
  if f[0]!='URI':rows.append(f)
 return rows
n=records('native-before');r=records('rust-'+label)
(p/f'normalized-{label}.json').write_text(json.dumps({'native':n,'rust':r},indent=2)+'\n')
cases=list(dict.fromkeys(x[1] for x in n))
out=[]
for c in cases:
 a=[x for x in n if x[1]==c];b=[x for x in r if x[1]==c]
 diff=[x for x in a if x not in b];extra=[x for x in b if x not in a]
 out.append({'case':c,'ordered_equal':a==b,'native_rows':len(a),'rust_rows':len(b),'native_only':diff,'rust_only':extra})
(p/f'comparison-{label}.json').write_text(json.dumps(out,indent=2)+'\n')
for x in out: print(x['case'],x['ordered_equal'],x['native_rows'],x['rust_rows'],'native-only',len(x['native_only']),'rust-only',len(x['rust_only']))
