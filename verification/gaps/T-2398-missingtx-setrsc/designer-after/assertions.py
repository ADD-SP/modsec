import json,sys
from pathlib import Path
out=Path(sys.argv[1]); stage=sys.argv[2]
rows={e:[s.split('\t') for s in (out/(e+'.raw')).read_text().splitlines()] for e in ['native','rust']}
def msgs(e,c,t): return [r for r in rows[e] if r[:3]==['MSG',c,t]]
def contains(e,c,t,rid,data): return any(r[3]==str(rid) and r[5]==data for r in msgs(e,c,t))
checks=[]
def check(name,value): checks.append({'assertion':name,'passed':bool(value)})
check('native reconstructed POST exact public witness 937303',contains('native','missingtx-reduced','post1',937303,'RESOURCE:::::rind|medlar|medlar'))
check('native reconstructed POST phase2 field 937304',contains('native','missingtx-reduced','post1',937304,'medlar'))
check('native reconstructed next GET sees medlar',contains('native','missingtx-reduced','get2',937304,'medlar'))
check('fresh GET lacks fruit predicate',all(r[3]!='937303' for r in msgs('native','missingtx-reduced','get0')))
for cfg in ['missing','computedempty','unbound','bound-before','bound-after','bound-computed']:
 check(cfg+' native POST unnamed witness',contains('native',cfg,'post1',948020,'RESOURCE:::::rind|medlar|medlar|medlar'))
 check(cfg+' native next GET unnamed witness',contains('native',cfg,'get2',948020,'RESOURCE:::::rind|medlar|medlar|medlar'))
 check(cfg+' native next GET after PUT sees damson',contains('native',cfg,'get4',948021,'RESOURCE:::::rind|damson|damson|damson'))
check('named preempty data intact on next GET',contains('native','bound-after-only','get2',948004,'medlar|medlar|salak||'))
check('empty switch after named write selects different record',contains('native','bound-after-only','post1',948032,'||||'))
check('empty selection later retains separate salak',contains('native','empty-reselect','get2',948004,'salak|salak|||'))
check('returning named selection restores medlar',contains('native','empty-reselect','get2',948020,'RESOURCE:quinceCrate::::rind|medlar|medlar|medlar'))
for cfg,label in [('named','quinceCrate'),('altered','mulberryBasket')]:
 check(cfg+' exact spelling identity',contains('native',cfg,'post1',948020,f'RESOURCE:{label}::::rind|medlar|medlar|medlar'))
for e in rows:
 check(e+' no missing/wrong positive predicates',not any(r[0]=='MSG' and r[3] in ['948023','948024'] for r in rows[e]))
 check(e+' request URI/method setup witness',contains(e,'named','post1',948001,'/orchard-box?RIND=stone&rind=peel|POST'))
 check(e+' no TX state leaks into fresh GET',not any(r[3] in ['948025','948026'] for r in msgs(e,'named','get0')))
comparison=json.loads((out/'comparison.json').read_text())
controls=['unbound','named','altered','initcol','named-reselect','quoted-empty','no-argument','public-case-reduced']
for cfg in controls: check(cfg+' paired equality',comparison[cfg]['equal'])
emptyconfigs=['missingtx-reduced','missing','computedempty','bound-before','bound-after-only','empty-reselect','bound-after','bound-computed']
for cfg in emptyconfigs:
 check(cfg+' '+stage+' runtime result', len(comparison[cfg]['rust_errors'])==7 if stage=='before' else comparison[cfg]['equal'])
check('quoted-empty reject both',comparison['quoted-empty']['native_load']==comparison['quoted-empty']['rust_load']=='rejected')
check('no-argument reject both',comparison['no-argument']['native_load']==comparison['no-argument']['rust_load']=='rejected')
# Document, do not misrepresent as compatible, the observed adjacent literal-colon mismatch.
check('unquoted-colon known mismatch recorded',comparison['literal-empty']['native_load']=='accepted' and comparison['literal-empty']['rust_load']=='rejected')
(out/'assertions.json').write_text(json.dumps(checks,indent=2)+'\n')
print(f'{sum(c["passed"] for c in checks)}/{len(checks)} assertions satisfied; compatibility is reported separately')
for c in checks:
 if not c['passed']: print('FAILED',c['assertion'])
raise SystemExit(any(not c['passed'] for c in checks))
