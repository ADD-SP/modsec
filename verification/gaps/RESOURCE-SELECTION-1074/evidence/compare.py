from pathlib import Path
from collections import Counter
import json,sys
p=Path(__file__).parent
label=sys.argv[1] if len(sys.argv)>1 else 'before'
def records(name):
 rows=[]
 for line in (p/f'raw/{name}.tsv').read_text().splitlines():
  f=line.split('\t')
  if f[0]=='RETURN' and f[-1] in ['1','Ok(Continue)']: f[-1]='COMPLETE'
  if f[0]=='LOAD' and f[2]=='ERR': f=f[:3] # rejection cause remains raw; no wording equality claim
  if f[0]!='URI': rows.append(f)
 return rows
n=records('native-before');r=records('rust-'+label)
(p/f'normalized-{label}.json').write_text(json.dumps({'native':n,'rust':r},indent=2)+'\n')
cases=list(dict.fromkeys(x[1] for x in n));out=[]
for c in cases:
 a=[x for x in n if x[1]==c];b=[x for x in r if x[1]==c]
 out.append({'case':c,'ordered_equal':a==b,'native_rows':len(a),'rust_rows':len(b),'native_only':[x for x in a if x not in b],'rust_only':[x for x in b if x not in a]})
(p/f'comparison-{label}.json').write_text(json.dumps(out,indent=2)+'\n')
# Explicit bounded assertions differ from compatibility: evaluate the native-derived contract in each engine.
def has(rows,c,tx,phase,rid,msg=None,data=None):
 return any(x[:5]==['MSG',c,str(tx),str(phase),str(rid)] and (msg is None or x[5]==msg) and (data is None or x[6]==data) for x in rows)
checks=[]
for engine,rows in [('native',n),('rust',r)]:
 def ck(name,result): checks.append({'engine':engine,'assertion':name,'pass':bool(result)})
 ck('public fence: fig predicate phase1 and phase2; no kiwi',has(rows,'public-item1',0,1,963004) and has(rows,'public-item1',0,2,963006) and not has(rows,'public-item1',0,1,963005))
 for c in ['computed-before','computed-after','header-before','header-after','missing-before','missing-after']:
  ck(c+': selected tx1 retained fig message/logdata, count and direct/later predicates',has(rows,c,1,1,984004,'read=fig','fig') and has(rows,c,1,1,984005) and has(rows,c,1,1,984007) and has(rows,c,1,2,984012))
  ck(c+': selected write remains visible to unselected tx5',has(rows,c,5,1,984004,'read=lemon','lemon'))
  ck(c+': all called phases complete',all(x[-1]=='COMPLETE' for x in rows if x[0]=='RETURN' and x[1]==c))
 for c in ['computed-empty-first','header-empty-first']:
  ck(c+': selected writer visible in unselected tx1',has(rows,c,1,1,984004,'read=fig','fig') and has(rows,c,1,1,984007))
 for c in ['named-before','dynamic-named-before']:
  ck(c+': selected bucket initially hides fig',has(rows,c,1,1,984004,'read=','') and has(rows,c,1,1,984006) and not has(rows,c,1,1,984007))
  ck(c+': selected lemon and isolated unbound fig',has(rows,c,4,1,984004,'read=lemon','lemon') and has(rows,c,5,1,984004,'read=fig','fig'))
 ck('all accepted configurations: absent-member negation and kiwi negative never log',not any(x[0]=='MSG' and x[4] in ['984009','984010','985009','985010'] for x in rows))
 ck('altered labels: selected tx1 plum direct and retained message',has(rows,'altered-computed',1,1,985004,'read=plum','plum') and has(rows,'altered-computed',1,1,985007))
(p/f'assertions-{label}.json').write_text(json.dumps(checks,indent=2)+'\n')
print('configs',len(out),'ordered_equal',sum(x['ordered_equal'] for x in out))
for x in out:print(x['case'],x['ordered_equal'],x['native_rows'],x['rust_rows'])
for engine in ['native','rust']:
 s=[x for x in checks if x['engine']==engine];print(engine,'assertions',sum(x['pass'] for x in s),'/',len(s))
