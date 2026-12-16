from pathlib import Path
import json,re
p=Path(__file__).parent
all={}; comparisons=[]
for f in sorted((p/'fixtures').glob('*.conf')):
 row={}
 for mode in ['native','pre','post']:
  s=(p/'raw'/mode/(f.stem+'.out')).read_text();err=(p/'raw'/mode/(f.stem+'.err')).read_text()
  assert int((p/'raw'/mode/(f.stem+'.exit')).read_text())==0
  assert bytes.fromhex(next(x[7:] for x in s.splitlines() if x.startswith('source=')))==f.read_bytes()
  load=next(x[5:] for x in s.splitlines() if x.startswith('load='))
  accepted=(int(load)>=0) if mode=='native' else load=='ok'
  obj={'accepted':accepted,'transactions':[],'raw_load':load,'stderr':err}
  tx=None
  for line in s.splitlines():
   if line.startswith('tx='):
    m=re.match(r'tx=(\d+) method=(\w+) .*headers=(.*)',line)
    tx={'ordinal':int(m[1]),'method':m[2],'phases':{'headers':m[3]},'events':[],'rust_values':[]};obj['transactions'].append(tx)
   elif tx is not None:
    if line.startswith('message='):
     id,msg,data=line[8:].split('|');tx['events'].append([int(id),bytes.fromhex(msg).decode(),bytes.fromhex(data).decode()])
    elif line.startswith('value='):tx['rust_values'].append(line[6:])
    elif '=' in line:
     k,v=line.split('=',1)
     if k in ['body','response_headers','response_body','logging']:tx['phases'][k]=v
  row[mode]=obj
 def sem(obj):
  return {'accepted':obj['accepted'],'transactions':[{'ordinal':t['ordinal'],'method':t['method'],'events':t['events'],'phases':{k:('continue' if v in ['1','Ok(Continue)'] else v) for k,v in t['phases'].items()}} for t in obj['transactions']]}
 pre=sem(row['pre']);post=sem(row['post']);native=sem(row['native'])
 comparisons.append({'fixture':f.name,'pre_native_equal':pre==native,'post_native_equal':post==native,'changed':pre!=post})
 all[f.name]=row
(p/'normalized.json').write_text(json.dumps(all,indent=2))
(p/'comparisons.json').write_text(json.dumps(comparisons,indent=2))
(p/'summary.tsv').write_text('fixture\tpre_equal\tpost_equal\tchanged\n'+''.join(f"{x['fixture']}\t{x['pre_native_equal']}\t{x['post_native_equal']}\t{x['changed']}\n" for x in comparisons))
print('fixtures',len(comparisons),'before equal',sum(x['pre_native_equal'] for x in comparisons),'after equal',sum(x['post_native_equal'] for x in comparisons),'changed',sum(x['changed'] for x in comparisons))
print('post differences:',[x['fixture'] for x in comparisons if not x['post_native_equal']])
print('regressed:',[x['fixture'] for x in comparisons if x['pre_native_equal'] and not x['post_native_equal']])
