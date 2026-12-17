from pathlib import Path
import json,sys
root=Path(__file__).parent
label=sys.argv[1]; p=root/('raw-'+label)
def obs(c,e):return json.loads((p/(c+'.'+e+'.normalized.json')).read_text())
checks=[]
def check(name,condition):checks.append(dict(assertion=name,passed=bool(condition)))
for c in ['altered_lower','altered_mixed','altered_upper','altered_literal']:
 n=obs(c,'native');r=obs(c,'rust')
 for e,a in [('native',n),('rust',r)]:
  for i in range(12):
   check(f'{c}/{e}/{i}: method then URI controls', [x[2] for x in a if x[0]==str(i)][:2]==['224400','224401'])
  check(f'{c}/{e}: fresh miss and repeated final transaction', [x[1:] for x in a if x[0]=='0']==[x[1:] for x in a if x[0]=='11'] and all(x[4]=='0|empty|empty|0' for x in a if x[0] in ['5','10'] and x[2]=='224406'))
 expected_hits=[1,1,1,1,1,0,0,2,1,1,0,1];expected_counts=[1,1,1,1,1,0,1,2,2,2,0,1]
 if c=='altered_literal':expected_hits[4]=0;expected_counts[4]=0
 for i,(h,co) in enumerate(zip(expected_hits,expected_counts)):
  later=[x[4].split('|') for x in n if x[0]==str(i) and x[2]=='224406']
  check(f'{c}/native/{i}: expected hits,count',len(later)==1 and later[0][0]==str(h) and later[0][-1]==str(co))
 # Explicit limited subset: rule identity/order, message, selected value, TX hit/count; do NOT call name metadata equal.
 def limited(a):
  out=[]
  for x in a:
   v=x[:]
   if v[2]=='224403':v[4]=v[4].split('|')[-1]
   if v[2]=='224406':s=v[4].split('|');v[4]='|'.join([s[0],s[1],s[3]])
   out.append(v)
  return out
 eq=sum([x for x in limited(n) if x[0]==str(i)]==[x for x in limited(r) if x[0]==str(i)] for i in range(12))
 print(c,'limited non-name-metadata equality',str(eq)+'/12')
for c in ['public_plain','public_msg','public_literal']:
 check(c+': original public ordered OBS equality',obs(c,'native')==obs(c,'rust'))
(p/'assertions.json').write_text(json.dumps(checks,indent=2)+'\n')
print('known-answer/control assertions',sum(x['passed'] for x in checks),'/',len(checks))
if not all(x['passed'] for x in checks):sys.exit(1)
