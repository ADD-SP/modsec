import json,sys
from pathlib import Path
p=Path(__file__).parent
label=sys.argv[1] if len(sys.argv)>1 else 'before'
d=json.loads((p/f'normalized-{label}.json').read_text())
checks=[]
def ids(rows,c,t,phase='1'):return [r[4] for r in rows if r[:4]==['MSG',c,str(t),phase]]
def value(rows,c,t,id='974004'):return [r[6] for r in rows if r[:5]==['MSG',c,str(t),'1',id]]
for engine,rows in d.items():
 def ck(name,result):checks.append({'engine':engine,'assertion':name,'passed':bool(result)})
 ck('all seven fixtures load',len([r for r in rows if r[0]=='LOAD' and r[2]=='OK'])==7)
 ck('exact-public positive phase1', '963004' in ids(rows,'minimal-unbound',0))
 ck('exact-public positive phase2','963006' in ids(rows,'minimal-unbound',0,'2'))
 ck('exact-public negative absent','963005' not in ids(rows,'minimal-unbound',0))
 ck('altered member/value positive','973004' in ids(rows,'altered',0))
 ck('absent count-zero and no negative predicate','974005' in ids(rows,'sequence',0) and '974010' not in ids(rows,'sequence',0))
 ck('retained plum positive','974007' in ids(rows,'sequence',2) and value(rows,'sequence',2)==['plum'])
 ck('changed pear positive','974008' in ids(rows,'sequence',3) and value(rows,'sequence',3)==['pear'])
 ck('present-empty count-one,empty,negated positive',all(x in ids(rows,'sequence',9) for x in ['974006','974009','974010']) and value(rows,'sequence',9)==[''])
 ck('bound absent hides unbound pear',value(rows,'selection',5)==[''] and '974005' in ids(rows,'selection',5))
 ck('bound kiwi direct and later predicates','974014' in ids(rows,'selection',7) and '974015' in ids(rows,'selection',7,'2'))
 ck('fresh unselected returns pear not bound kiwi',value(rows,'selection',8)==['pear'])
 ck('computed-empty control selected read plum',value(rows,'computed-empty',1)==['plum'])
 ck('missing-TX control selected read plum',value(rows,'missing-tx',1)==['plum'])
(p/f'assertions-{label}.json').write_text(json.dumps(checks,indent=2)+'\n')
for e in ['native','rust']:
 a=[x for x in checks if x['engine']==e];print(e,sum(x['passed'] for x in a),'/',len(a),'assertions')
