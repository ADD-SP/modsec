from pathlib import Path
import json
root=Path(__file__).resolve().parent; a=root/'occurrence-after'; b=root/'occurrence-before'
counts={}
for side in ['native','rust']:
 counts[side]={}
 for kind in ['actions','chain','distinct','anonymous']:
  def records(d):
   lines=(d/'out'/f'{side}-{kind}.tsv').read_text().splitlines()
   return [x.replace('/tmp/occurrence-before','<FIXTURES>').replace('/tmp/after-evidence/occurrence-after','<FIXTURES>') for x in lines if x.split('\t')[0] in ['INPUT','MSG','TAGS','PHASE','STABLE','MEMORY','DECL','LEGACY','DISRUPTIVE']]
  before,after=records(b),records(a)
  assert len(before)==len(after)
  changes=[(x,y) for x,y in zip(before,after) if x!=y]
  assert all(side=='rust' and x.startswith('MSG\t') and x.rsplit('\t',1)[0]==y.rsplit('\t',1)[0] for x,y in changes),changes[:2]
  counts[side][kind]=len(changes)
(root/'before-after-record-changes.json').write_text(json.dumps(counts,indent=2)+'\n')
print(counts)
