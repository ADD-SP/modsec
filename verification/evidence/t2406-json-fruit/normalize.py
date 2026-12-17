import json,sys,hashlib
from pathlib import Path
p=Path(__file__).resolve().parent
stage=sys.argv[1] if len(sys.argv)>1 else 'before'
def unique_keys(items):
 d={}
 for k,v in items:
  assert k not in d, f'duplicate JSON key {k}'
  d[k]=v
 return d
def load_records(paths):
 rows=[]
 for f in paths:
  for line in f.read_text().splitlines():
   if line.strip():rows.append(json.loads(line,object_pairs_hook=unique_keys))
 return rows
cases=[r.split('\t') for r in (p/'fixtures/cases.tsv').read_text().splitlines()]
native=load_records([p/'raw/native-AZ.audit',p/'raw/native-ACEZ.audit'])
byid={r['transaction']['unique_id']:r for r in native}; assert len(native)==len(byid)==len(cases)
server_ids={}; timestamps={}
normalized=[]
for ident,parts,req,res in cases:
 record=byid[ident];t=record['transaction'];assert set(record)=={'transaction'}
 assert set(t)=={'client_ip','time_stamp','server_id','client_port','host_ip','host_port','unique_id','is_interrupted','request','response'}
 for k in ['client_ip','time_stamp','server_id','host_ip','unique_id']: assert type(t[k]) is str
 for k in ['client_port','host_port']:assert type(t[k]) is int
 assert type(t['is_interrupted']) is bool and t['is_interrupted'] is False
 assert (t['client_ip'],t['client_port'],t['host_ip'],t['host_port'])==('192.0.2.31',6131,'192.0.2.32',8081)
 assert set(t['request'])=={'method','http_version','hostname','uri'}|({'body'} if 'C' in parts else set())
 assert set(t['response'])=={'http_code'}|({'body'} if 'E' in parts else set())
 assert (t['request']['method'],t['request']['http_version'],t['request']['hostname'],t['request']['uri'])==('POST','1.1','basket.invalid','/fruit/'+ident)
 assert type(t['response']['http_code']) is int and t['response']['http_code']==202
 for key,section,filename in [('C','request',req),('E','response',res)]:
  if key in parts:
   expected='' if filename=='-' else (p/'fixtures'/filename).read_text()
   assert type(t[section]['body']) is str and t[section]['body']==expected
 sid=t['server_id'];ts=t['time_stamp']
 server_ids.setdefault(sid,f'<server-{len(server_ids)}>');timestamps.setdefault(ts,f'<time-{len(timestamps)}>')
 t['server_id']=server_ids[sid];t['time_stamp']=timestamps[ts];normalized.append(record)
(p/'native.normalized.json').write_text(json.dumps(normalized,indent=2)+'\n')
summary={'stage':stage,'cases':len(cases),'native_structural_assertions':'passed','native_server_id_distinct_count':len(server_ids),'native_timestamp_distinct_count':len(timestamps),'normalization':'Only server_id/time_stamp replaced by equality-preserving first-occurrence tokens; all transaction ids and all other parsed values retained.'}
if stage=='before':
 text=(p/'raw/rust-before.stdout').read_text();assert all(f'load {parts} rejected' in text for parts in ['AZ','ACEZ']);assert 'Unsupported' in text
 summary.update(rust='JSON configuration rejected with typed Unsupported; no transaction or fabricated JSON executed',comparison='native accepts and emits records; baseline Rust unavailable')
else:
 rust=load_records(sorted((p/'raw').glob('rust-after-*.json')))
 rbyid={r['transaction']['unique_id']:r for r in rust};assert len(rust)==len(rbyid)==len(cases)
 # Host chooses the same synthetic time and stable server identifier for every transaction.
 # Retain their equality association, not their literal random/wall-clock native spelling.
 rsids={};rts={};rn=[]
 for ident,*_ in cases:
  r=rbyid[ident];t=r['transaction'];rsids.setdefault(t['server_id'],f'<server-{len(rsids)}>');rts.setdefault(t['time_stamp'],f'<time-{len(rts)}>');t['server_id']=rsids[t['server_id']];t['time_stamp']=rts[t['time_stamp']];rn.append(r)
 (p/'rust-after.normalized.json').write_text(json.dumps(rn,indent=2)+'\n')
 differences=[{'id':cases[i][0],'native':n,'rust':r} for i,(n,r) in enumerate(zip(normalized,rn)) if n!=r]
 summary.update(rust_cases=len(rn),differences=differences,compatible_after_normalization=not differences)
(p/f'{stage}-comparison.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary))
