from pathlib import Path
import re,json
P=Path(__file__).resolve().parent
def parse(path,rust):
 result={};cur=None
 for line in path.read_text().splitlines():
  if line.startswith('SNAP '):
   a=line.split();cur=(a[1],a[2]);result[cur]={'tx':{},'messages':[]}
  elif cur and line.startswith('TX '):
   _,k,v=line.split(' ',2)
   if rust:
    m=re.fullmatch(r'Ok\(Some\("([0-9a-f]*)"\)\)',v)
    v=m[1] if m else None if v=='Ok(None)' else v
   elif v=='None':v=None
   result[cur]['tx'][k]=v
  elif cur and line.startswith('MSG '):
   if rust:
    m=re.fullmatch(r'MSG (\d+) Some\("([0-9a-f]*)"\) Some\("([0-9a-f]*)"\)',line)
   else:m=re.fullmatch(r'MSG (\d+) ([0-9a-f]*) ([0-9a-f]*) phase=\d',line)
   if not m:raise ValueError(line)
   result[cur]['messages'].append(list(m.groups()))
 return result
out=[]
for prefix,sides in [('', ['before','after']),('alias-case/', ['after'])]:
 native=parse(P/(prefix+'native.stdout'),False)
 for side in sides:
  rust=parse(P/(prefix+side+'.stdout'),True)
  common=sorted(set(native)&set(rust))
  rows=[]
  for key in common:
   same=native[key]==rust[key]
   rows.append({'case':key[0],'stage':key[1],'same_rule_tx_and_ordered_messages':same,'native':native[key],'rust':rust[key]})
  out.append({'scope':prefix or 'ordinary','rust':side,'all_common_equal':all(r['same_rule_tx_and_ordered_messages'] for r in rows),'observations':rows})
(P/'normalized.json').write_text(json.dumps(out,indent=2)+'\n')
for x in out:print(x['scope'],x['rust'],'common snapshots',len(x['observations']),'all_equal',x['all_common_equal'])
# Preserve the intended pre/post change distinctly from rule-level results.
before=(P/'before.stdout').read_text().splitlines();after=(P/'after.stdout').read_text().splitlines()
diff=[(a,b) for a,b in zip(before,after) if a!=b]
(P/'host-change.json').write_text(json.dumps({'line_counts':[len(before),len(after)],'changed_lines':diff},indent=2)+'\n')
print('pre/post host-only changed lines',len(diff))
