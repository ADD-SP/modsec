import json
from pathlib import Path
p=Path(__file__).resolve().parent
out={'before_sha':'abf35202bc2eca5561250d2e1a66e056caae4e34','after_sha':'877c71b7df17bc7d7e4254c94670c0f56417d925','configs':[],'assertions':[]}
def check(name,v):out['assertions'].append({'assertion':name,'passed':bool(v)})
def obs(l,c,e):return json.loads((p/f'raw-{l}/{c}.{e}.normalized.json').read_text())
for b,a in zip(json.loads((p/'raw-before/summary.json').read_text()),json.loads((p/'raw-after/summary.json').read_text())):
 c=a['config']; assert c==b['config']
 out['configs'].append({'config':c,'transactions':a['transactions'],'equal_before':b['equal_transactions'],'equal_after':a['equal_transactions'],'events_before':b['events'],'events_after':a['events']})
 check(c+': native ordered normalized observations unchanged',obs('before',c,'native')==obs('after',c,'native'))
 check(c+': both consumers exit zero',a['exit']=={'native':0,'rust':0})
 check(c+': restored input hashes match original', [x['sha256'] for x in b['physical_before']]==[x['sha256'] for x in a['physical_before']])
 if c.startswith('altered_'):
  def limited(rows):
   res=[]
   for row in rows:
    v=row[:]
    if v[2]=='224403':v[4]=v[4].split('|')[-1]
    if v[2]=='224406':s=v[4].split('|');v[4]='|'.join([s[0],s[1],s[3]])
    res.append(v)
   return res
  check(c+': limited non-name-metadata ordered equality after',limited(obs('after',c,'native'))==limited(obs('after',c,'rust')))
 if c in ['altered_literal','literal_plain','public_plain','public_msg','public_literal']:
  check(c+': Rust ordered normalized observations unchanged',obs('before',c,'rust')==obs('after',c,'rust'))
check('original numeric count exact ordered equality after',obs('after','counts_numeric','native')==obs('after','counts_numeric','rust'))
(p/'paired-analysis.json').write_text(json.dumps(out,indent=2)+'\n')
print(sum(x['passed'] for x in out['assertions']), '/',len(out['assertions']),'paired analysis assertions passed')
assert all(x['passed'] for x in out['assertions'])
