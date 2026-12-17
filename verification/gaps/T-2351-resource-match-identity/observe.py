from pathlib import Path
import json
p=Path(__file__).resolve().parent
native=p.joinpath('native.raw').read_text().splitlines()
for engine in ['before','after']:
 f=p/(engine+'.raw')
 if not f.exists():continue
 raw=f.read_text().splitlines()
 n=[x.split('\t') for x in native if x.startswith('MSG\t')]
 r=[x.split('\t') for x in raw if x.startswith('MSG\t')]
 p.joinpath(engine+'.normalized.json').write_text(json.dumps(r,indent=2)+'\n')
 p.joinpath('native.normalized.json').write_text(json.dumps(n,indent=2)+'\n')
 summary={'native_messages':len(n),'rust_messages':len(r),'ordered_keys_equal':[x[:5] for x in n]==[x[:5] for x in r],'equal_messages':sum(x==y for x,y in zip(n,r)), 'differing_messages':[{'native':x,'rust':y} for x,y in zip(n,r) if x!=y]}
 assert len([x for x in native if x.startswith('LOAD')])==6
 assert len([x for x in raw if x.startswith('LOAD')])==6
 assert len([x for x in native if x.startswith('PHASE')])==48
 assert len([x for x in raw if x.startswith('PHASE')])==48
 assert all(x.endswith('\t1') for x in native if x.startswith('PHASE'))
 assert all(x.endswith('\tContinue') for x in raw if x.startswith('PHASE'))
 assert not any(x[3] in ['87509','87511'] for x in n+r)
 assert sum(x[3]=='87501' for x in n)==24
 assert sum(x[3]=='87502' for x in n)==6
 p.joinpath(engine+'.comparison.json').write_text(json.dumps(summary,indent=2)+'\n')
 print(engine, 'messages',len(n),len(r),'ordered keys',summary['ordered_keys_equal'],'different',len(summary['differing_messages']))
 if engine=='after':assert n==r
