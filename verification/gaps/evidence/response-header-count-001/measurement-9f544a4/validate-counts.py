from pathlib import Path
import json, collections, re
p=Path('/tmp/probe923')
a=(p/'native-counts.out').read_text().splitlines()
b=(p/'rust-counts.out').read_text().splitlines()
rows=[line.split('\t') for line in (p/'cases.tsv').read_text().splitlines()]
keys=(p/'keys.txt').read_text().splitlines()
expected_order=[(r[0],str(phase)) for r in rows for phase in range(1,4)]
def groups(lines,kind):
 d=collections.defaultdict(list)
 for l in lines:
  f=l.split('|')
  if f[0]==kind:d[(f[1],f[2])].append(f[3:])
 return d
ma,mb=groups(a,'MSG'),groups(b,'MSG');ta,tb=groups(a,'TX'),groups(b,'TX')
assert list(ma)==list(mb)==list(ta)==list(tb)==expected_order
assert a[0]=='LOAD|9' and b[0]=='LOAD|OK'
assert [l.split('|')[1:3] for l in a if l.startswith('PHASE|')]==[list(x) for x in expected_order]
assert [l.split('|')[1:3] for l in b if l.startswith('PHASE|')]==[list(x) for x in expected_order]
assert all(l.endswith('|1') for l in a if l.startswith(('SETUP|','PHASE|')))
assert all(l.endswith('|Continue') for l in b if l.startswith('PHASE|'))
assert ma==mb and ta==tb
out=['case\tphase\ttotal\tliteral\tanchored_name\tpreviously_differing']
prior=0
for name,timing,hs in rows:
 fields=[] if hs=='-' else hs.split(';')
 n=len(fields);hit=sum(h.split('=')[0]=='X-Basket' for h in fields)
 for phase in range(1,4):
  k=(name,str(phase)); attached=timing=='pre' or timing=='between' and phase>=2
  vals=[n,hit,hit] if attached else [0,0,0]
  expected_msgs=[]
  for q in range(1,phase+1):
   active=timing=='pre' or timing=='between' and q>=2
   v=[n,hit,hit] if active else [0,0,0]
   expected_msgs.extend([[str(894000+10*q+s),f'c{q}s{s}',str(v[s]),''] for s in range(3)])
  assert ma[k]==expected_msgs,(k,ma[k],expected_msgs)
  expected_tx=[]
  for key in keys:
   match=re.fullmatch(r'c([123])s([012])',key)
   value='missing'
   if match and int(match[1])<=phase:
    q,s=map(int,match.groups());active=timing=='pre' or timing=='between' and q>=2
    value='present:'+str(([n,hit,hit] if active else [0,0,0])[s])
   expected_tx.append([key,value])
  assert ta[k]==expected_tx,k
  # Historical mismatch includes retained messages and TX from earlier phases.
  different=bool(hit and attached)
  prior+=different
  out.append(f'{name}\t{phase}\t'+ '\t'.join(map(str,vals))+f'\t{different}')
assert prior==20
(p/'ordered-count-table.tsv').write_text('\n'.join(out)+'\n')
summary={'snapshots':36,'matching_snapshots':36,'previously_differing_now_matching':prior,'MSG_rows_per_client':len([l for l in a if l.startswith('MSG|')]),'TX_rows_per_client':len([l for l in a if l.startswith('TX|')]),'case_order':[r[0] for r in rows],'native_load':a[0],'rust_load':b[0],'native_phase_return_counts':dict(collections.Counter(l.split('|')[-1] for l in a if l.startswith('PHASE|'))),'rust_phase_result_counts':dict(collections.Counter(l.split('|')[-1] for l in b if l.startswith('PHASE|')))}
(p/'validation.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary))
