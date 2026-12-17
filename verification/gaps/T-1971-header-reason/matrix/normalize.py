import re,json,pathlib
p=pathlib.Path(__file__).parent
def q(s,k):
 m=re.search(r'\b'+k+r'=("(?:(?:\\.)|[^"\\])*")',s)
 return json.loads(m[1]) if m else None
def parse(file,native):
 out=[];snaps=[];calls=[];cases=[];tx={}
 for s in file.read_text().splitlines():
  if s.startswith('case='):cases.append(s.split()[0][5:])
  if s.startswith(('connection=','p1=','p2=','p3=','p4=','p5=')):calls.append([cases[-1],s])
  if s.startswith('snapshot='):
   key=re.search(r'snapshot=(\S+)',s)[1]
   snaps.append([key,int(re.search(r'messages=(\d+)',s)[1])])
   if not native:
    t=int(re.search(r'tx=(\d+)',s)[1]);label=key.split(':')[0];tx.setdefault(label,t);assert tx[label]==t
  if not s.startswith('record='):continue
  key=re.search(r'record=(\S+)',s)[1]
  assert ('associated=1' in s) if native else ('associated=true' in s)
  phase=int(re.search(r'phase=(\d+)',s)[1]);rid=int(re.search(r'\bid=(\d+)',s)[1])
  if native:
   path=q(s,'path');line=int(re.search(r'line=(\d+)',s)[1]);msg=q(s,'msg')
   reason={'native_match':q(s,'match'),'native_reference':q(s,'reference')}
  else:
   path=json.loads(re.search(r'path: ("[^"]*")',s)[1]);line=int(re.search(r'line: (\d+)',s)[1]);msg=json.loads(re.search(r'message: Some(\(".*?"\))',s)[1][1:-1])
   raw=s.split(' reason=',1)[1];reason={'rust_raw':raw}
   if raw.startswith('Some(RequestHeaderEquals'):
    for k in ['matched_name','matched','expected']:
     a=json.loads(re.search(k+r': (\[[^\]]*\])',raw)[1]);reason[k]=bytes(a).decode('ascii')
   assert 'decision: Ordinary' in s and 'status: None' in s
  out.append({'key':key,'phase':phase,'id':rid,'path':path,'line':line,'msg':msg,'reason':reason})
 assert len(set(tx.values()))==len(tx)
 return {'records':out,'snapshots':snaps,'calls':calls,'transaction_ids':tx}
report={}
for fixture in ['shared','quiet','transformed','negated','contains','upper','upper-ordinary']:
 n=parse(p/(fixture+'.native.out'),True);r=parse(p/(fixture+'.rust.out'),False)
 common=lambda d:[{k:v for k,v in x.items() if k not in ['reason','path']} for x in d['records']]
 report[fixture]={'native':n,'rust':r,'ordered_common_equal':common(n)==common(r),'snapshot_counts_equal':n['snapshots']==r['snapshots']}
 assert report[fixture]['ordered_common_equal'],fixture
 assert report[fixture]['snapshot_counts_equal'],fixture
 assert all('=1' in s for _,s in n['calls'])
 assert all('Ok(Continue)' in s for _,s in r['calls'])
 assert (p/(fixture+'.rust.err')).read_bytes()==b''
 for nr,rr in zip(n['records'],r['records']):
  assert nr['path']==rr['path']
  reason=rr['reason']
  if 'matched_name' in reason:
   assert reason['matched_name'] in nr['reason']['native_match']
   assert reason['matched']==reason['expected']=='kiwi'
   assert "parameter `kiwi'" in nr['reason']['native_match']
report['load_errors']={}
for f in ['empty-operand','invalid-phase']:
 n=(p/(f+'.native.out')).read_text();r=(p/(f+'.rust.out')).read_text()
 assert 'load=-1' in n and 'load=rejected' in r
 report['load_errors'][f]={'native':n,'rust':r,'both_rejected':True}
# Retain separate representations. Never turn a missing Rust reason into native parity.
for f in ['transformed','negated','contains','upper']:
 assert all(r['reason']['rust_raw']=='None' for r in report[f]['rust']['records'])
for r in report['shared']['rust']['records']:
 assert ('matched_name' in r['reason']) == (not r['key'].startswith('ambiguous:'))
assert all(n==0 for _,n in report['quiet']['native']['snapshots'])
assert all(n==0 for _,n in report['upper-ordinary']['native']['snapshots'])
for side in ['native','rust']:
 s=dict(report['shared'][side]['snapshots'])
 assert s['repeat5:5']==3 and s['repeat5:6']==4
 assert s['fresh_miss:5']==0 and s['fresh_positive:5']==3
 assert s['absent:5']==0 and s['empty:5']==0
 for label in ['positive','case','repeated_unique','empty_then_match','ambiguous','repeat5','fresh_positive']:
  assert s[label+':1']==1 and s[label+':2']==2
  assert s[label+':0']==0
(p/'normalized.json').write_text(json.dumps(report,indent=2)+'\n')
for f,d in report.items():
 if f=='load_errors':continue
 unique={x['key'].split(':')[0]+':'+x['key'].rsplit(':',1)[1] for x in d['native']['records']}
 print(f,'snapshots',len(d['native']['snapshots']),'cumulative_records',len(d['native']['records']),'unique_occurrences',len(unique),'ordered_common_equal',d['ordered_common_equal'])
print('PASS: own-transaction association, exact origin, phase and occurrence order; reason availability and native references preserved separately; two paired load rejections.')
