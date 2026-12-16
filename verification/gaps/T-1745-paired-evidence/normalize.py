import json,re
from pathlib import Path
root=Path(__file__).resolve().parent
native=root.parent/'t1745-native'
pattern=re.compile(r'RETAINED id=(\d+) origin=(".*?") line=(\d+) msg=(".*?") data=(".*?")$')
def norm(path,is_native=False):
 text=path.read_text(); txs=[]; rows=[]; accepted=('LOAD accept' in text) if not is_native else not any('result=-' in l for l in text.splitlines() if l.startswith('LOAD '))
 for line in text.splitlines():
  if line.startswith('TX '):
   rows=[];txs.append(dict(tx=int(line.split()[1]),method=line.split('method=')[1].split()[0],messages=rows,host=[]))
  m=pattern.fullmatch(line)
  if m:
   id,origin,n,msg,data=m.groups()
   rows.append(dict(id=int(id),origin=json.loads(origin),line=int(n),msg=json.loads(msg),data=json.loads(data)))
  if line.startswith('HOST '):
   id=int(re.search(r'id=(\d+)',line)[1]);msg=re.search(r'msg=(".*?") data=(".*?")$',line)
   txs[-1]['host'].append(dict(id=id,msg=json.loads(msg[1]),data=json.loads(msg[2])))
 return dict(accepted=accepted,transactions=txs)
ns={c['case']+'-'+c['mode']:norm(native/'raw'/f"{c['case']}-{c['mode']}.stdout",True) for c in json.loads((native/'commands.json').read_text())}
rs={c['key']:norm(root/'raw'/f"{c['key']}.stdout") for c in json.loads((root/'rust-commands.json').read_text())}
(root/'normalized.json').write_text(json.dumps(dict(native=ns,rust=rs),indent=2)+'\n')
lines=['|Case / origin mode|Before composed vs native|After composed vs native|After legacy vs native|After stream vs native|','|---|---|---|---|---|']
for case in dict.fromkeys(c['case'] for c in json.loads((native/'commands.json').read_text())):
 cells=[]
 for v,route in [('before','composed'),('after','composed'),('after','legacy'),('after','stream')]:
  differences=[]
  for mode in ['shared','path']:
   expected=ns[f'{case}-{mode}'];actual=rs[f'{v}-{route}-{case}-{mode}']
   if actual==expected: detail='equal'
   elif actual['accepted']!=expected['accepted']:detail='reject vs accept' if not actual['accepted'] else 'accept vs reject'
   else:
    left=[m for tx in expected['transactions'] for m in tx['messages']];right=[m for tx in actual['transactions'] for m in tx['messages']]
    no_line=lambda rows:[{k:v for k,v in m.items() if k!='line'} for m in rows]
    detail='line only' if no_line(left)==no_line(right) else 'execution/labels differ'
   differences.append(detail)
  cells.append(differences)
 for i,mode in enumerate(['shared','path']):
  lines.append('|'+case+' / '+mode+'|'+'|'.join(c[i] for c in cells)+'|')
(root/'SUMMARY.md').write_text('\n'.join(lines)+'\n')
print('\n'.join(lines))
