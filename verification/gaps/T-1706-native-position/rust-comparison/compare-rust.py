from pathlib import Path
import json,re,csv
root=Path(__file__).resolve().parent
allrows=[]
def parse(path,rust):
 text=path.read_text()
 if path.stem=='fresh_literal':
  assert ('LOAD rejected' if rust else 'LOAD -1') in text and '\nTX ' not in text
  return []
 assert text.startswith('LOAD accepted' if rust else 'VERSION '),path
 groups=text.split('\nTX ')[1:]; assert len(groups)==8,(path,len(groups))
 result=[]
 for index,b in enumerate(groups,1):
  def line(prefix): return next(x for x in b.splitlines() if x.startswith(prefix))
  conn=line('CONNECTION '); headers=line('HEADERS_RESULT '); body=line('BODY_RESULT ')
  read=line('READ headers ')
  def value(key):
   if rust:
    s=re.search(r'TX:'+key+r'=(Ok\(None\)|Ok\(Some\(\[Value \{ key: None, bytes: \[([0-9, ]*)\] \}\]\)\))',read)
    assert s,(path,index,key,read)
    return None if s[2] is None else bytes(int(x) for x in s[2].split(',') if x.strip()).decode()
   s=re.search(r'TX:'+key+r'="([^"]*)"',read);assert s
   return None if s[1]=='<absent>' else s[1]
  messages=[]
  for l in b.splitlines():
   if not l.startswith('RETAINED_BODY '):continue
   pattern=r'id=(\d+) msg=Some\("([^"]*)"\) data=Some\("([^"]*)"\)' if rust else r'id=(\d+) msg="([^"]*)" data="([^"]*)"'
   m=re.search(pattern,l);assert m,(path,l)
   messages.append([int(m[1]),m[2],m[3]])
  fresh=line('READ fresh ')
  assert all(('TX:'+k+'=Ok(None)' if rust else 'TX:'+k+'="<absent>"') in fresh for k in ['hit','later','observed'])
  result.append(dict(transaction=index,connection=conn,headers=headers,body=body,hit=value('hit'),later=value('later'),observed=value('observed'),messages=messages))
 return result
for path in sorted((root/'rules').glob('*.conf')):
 case=path.stem
 native=parse(root/'raw'/f'{case}.txt',False)
 before=parse(root/'rust-raw/before'/f'{case}.txt',True)
 after=parse(root/'rust-raw/after'/f'{case}.txt',True)
 for n,b,a in zip(native,before,after):
  def equal(r):
   return r['headers']=='HEADERS_RESULT Ok(Continue)' and r['body']=='BODY_RESULT Ok(Continue)' and all(r[k]==n[k] for k in ['hit','later','observed','messages'])
  allrows.append(dict(case=case,transaction=n['transaction'],native=n,before=b,after=a,before_equal=equal(b),after_equal=equal(a)))
(root/'normalized.json').write_text(json.dumps(allrows,indent=2)+'\n')
with (root/'comparison.tsv').open('w') as f:
 w=csv.writer(f,delimiter='\t');w.writerow(['case','tx','before_equal','after_equal','native_hit','before_hit','after_hit','before_headers','after_headers','native_ids','after_ids'])
 for r in allrows:w.writerow([r['case'],r['transaction'],r['before_equal'],r['after_equal'],r['native']['hit'],r['before']['hit'],r['after']['hit'],r['before']['headers'],r['after']['headers'],[m[0] for m in r['native']['messages']],[m[0] for m in r['after']['messages']]])
lines=[f"24 accepted configurations x 8 ordered transactions = {len(allrows)}; expected rejection retained separately."]
for case in sorted({r['case'] for r in allrows}):
 rows=[r for r in allrows if r['case']==case]
 lines.append(f"{case}: before_equal={sum(r['before_equal'] for r in rows)}/8 after_equal={sum(r['after_equal'] for r in rows)}/8; hits native/before/after="+' / '.join(str([r['transaction'] for r in rows if r[k]['hit']=='kiwi']) for k in ['native','before','after']))
(root/'comparison-summary.txt').write_text('\n'.join(lines)+'\n')
print('\n'.join(lines))
boundary={'fresh_name','fresh_value','later_failed','later_failed_name','later_matched','later_matched_name'}
assert len(allrows)==192
assert all(r['after_equal'] for r in allrows if r['case'] not in boundary)
assert not any(r['after_equal'] for r in allrows if r['case'] in boundary)
for prefix in ['before','after']:
 status=(root/'rust-raw'/prefix/'run-status.txt').read_text().splitlines()
 assert len(status)==25
 assert all(l.endswith(' 3') if l.startswith('fresh_literal ') else l.endswith(' 0') for l in status)
 for r in allrows:
  assert r[prefix]['connection']=='CONNECTION Ok(Continue)'
for case in ['two_value','two_name','three_value','three_name']:
 for i in range(1,9):
  a=next(r for r in allrows if r['case']==case and r['transaction']==i)
  b=next(r for r in allrows if r['case']=='minimal_'+case and r['transaction']==i)
  assert a['after']['hit']==b['after']['hit']
print('Measurement checks PASS: all phases called and preserved (including errors); 144 in-scope full observations equal; 48 known missing-context boundary observations retained, not counted compatible.')
