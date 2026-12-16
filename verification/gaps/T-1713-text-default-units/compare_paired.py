#!/usr/bin/env python3
from pathlib import Path
import re, collections
root=Path(__file__).resolve().parent
rows=[]; mismatches=[];counts=collections.Counter()
def parse(p,native=False):
 s=p.read_text(); accepted=('LOAD accepted' in s) if not native else not bool(re.search(r'LOAD .*result=-1',s))
 tx=[]
 for part in s.split('\nTX ')[1:]:
  host=re.findall(r'^HOST (.*)$',part,re.M); kept=re.findall(r'^RETAINED (.*)$',part,re.M)
  assert host==kept, (p,'host versus retained')
  assert re.search(r'HEADERS (?:1|Ok\(Continue\)) retained=',part), (p,'phase outcome')
  tx.append(kept)
 if accepted:
  assert len(tx)==3, p
  assert tx[0]==tx[2] and tx[1]==[],(p,'fresh reuse')
 return accepted,tx
for scope in ['.','get-scope']:
 p=root/scope
 for f in sorted((p/'rust-raw').glob('*_*.txt')):
  m=re.match(r'(old|new)_(method|sources|load|composed)_(.*)\.txt',f.name)
  if not m:continue
  rev,api,case=m.groups()
  rust=parse(f); native=parse(p/'raw'/f'{case}.txt',True)
  counts[(scope,rev,api,'accepted' if rust[0] else 'rejected')]+=1
  same='not-evaluated'
  if rust[0]:
   same=str(native[0] and rust[1]==native[1])
   if same!='True':mismatches.append(str(f.relative_to(root)))
  rows.append('\t'.join([scope,rev,api,case,str(native[0]),str(rust[0]),same]))
(root/'paired-results.tsv').write_text('scope\trevision\tapi\tcase\tnative_accepts_sequential_units\trust_accepts\taccepted_transaction_records_equal\n'+'\n'.join(rows)+'\n')
for k,v in sorted(counts.items()):print(*k,v)
print('Rust accepted mismatches',len(mismatches));print('\n'.join(mismatches))
assert not mismatches
print(f'PASS {len(rows)} Rust loads; every accepted Rust case has equal ordered native host/retained ID/message/data and hit/miss/fresh outcomes. Explicit load rejections are tabulated, not compatibility passes.')
