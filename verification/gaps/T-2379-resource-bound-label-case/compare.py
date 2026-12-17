import json,sys
from pathlib import Path
r=Path(sys.argv[1]);which=sys.argv[2] if len(sys.argv)>2 else 'before'
def rows(file,prefix):return [l.split('\t') for l in (r/file).read_text().splitlines() if l.startswith(prefix+'\t')]
n=rows('native.raw','MSG');s=rows(which+'.raw','MSG')
out={}
for name in (r/'configs.txt').read_text().splitlines():
 a=[x for x in n if x[1]==name]; b=[x for x in s if x[1]==name]
 diffs=[]
 for case in range(1,8):
  aa=[x for x in a if x[2]==str(case)];bb=[x for x in b if x[2]==str(case)]
  if aa!=bb:diffs.append({'transaction':case,'native':aa,'rust':bb})
 out[name]={'native_messages':len(a),'rust_messages':len(b),'different_transactions':len(diffs),'differences':diffs}
(r/(which+'.comparison.json')).write_text(json.dumps(out,indent=2)+'\n')
(r/(which+'.normalized.json')).write_text(json.dumps({'native':n,'rust':s},indent=2)+'\n')
assert len(rows('native.raw','PHASE'))==210
assert len(rows(which+'.raw','PHASE'))==210
assert all(x[-1]=='1' for x in rows('native.raw','PHASE'))
assert all(x[-1]=='Continue' for x in rows(which+'.raw','PHASE'))
assert all(x[3] not in ['937410','937411'] for x in n+s)
# Exact public input establishes native key aliasing while display spelling stays selected.
assert ['MSG','public-exact','5','937406','damson','RESOURCE:citrusCrate::::rind|damson'] in n
assert ['MSG','public-exact','4','937406','damson','RESOURCE:CitrusCrate::::rind|damson'] in n
assert ['MSG','public-unrelated','5','937405','medlar','RESOURCE:citrusCrate::::rind|medlar'] in n
assert all(x not in n for x in [['MSG','retained','6','937409','retained','RESOURCE:tropicalCrate::::kernel|salak']])
print(json.dumps({k:{kk:vv for kk,vv in v.items() if kk!='differences'} for k,v in out.items()},indent=2))
print('Structural and discriminating native assertions passed; equality is reported separately, not asserted for BEFORE.')
