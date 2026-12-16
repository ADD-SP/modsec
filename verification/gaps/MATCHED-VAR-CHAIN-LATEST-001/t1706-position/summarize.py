from pathlib import Path
import re,csv
root=Path(__file__).resolve().parent
rows=[]
positive={}
for p in sorted((root/'raw').glob('*.txt')):
 text=p.read_text()
 if not text.startswith('VERSION '): continue
 if p.stem=='fresh_literal':
  assert 'LOAD -1' in text and '\nTX ' not in text
  continue
 assert re.search(r'LOAD [1-9][0-9]* ERROR ""',text),p
 groups=text.split('\nTX ')[1:]
 assert len(groups)==8,(p,len(groups))
 positive[p.stem]=[]
 for index,b in enumerate(groups,1):
  assert b.startswith(str(index)+' URI ')
  for phase in ('CONNECTION','URI_RESULT','HEADERS_RESULT','BODY_RESULT'):
   assert '\n'+phase+' 1\n' in '\n'+b,(p,index,phase)
  fresh=[l for l in b.splitlines() if l.startswith('READ fresh')][0]
  assert fresh.count('"<absent>"')==5,(p,index,fresh)
  headers=[l for l in b.splitlines() if l.startswith('READ headers')][0]
  hit='TX:hit="kiwi"' in headers
  if hit: positive[p.stem].append(index)
  host=[l.removeprefix('HOST ') for l in b.splitlines() if l.startswith('HOST ')]
  retained=[l.removeprefix('RETAINED_BODY ') for l in b.splitlines() if l.startswith('RETAINED_BODY ')]
  assert host==retained,(p,index,host,retained)
  rows.append([p.stem,index,hit,'TX:later="mango"' in headers,','.join(re.search(r'id=(\d+)',l).group(1) for l in host),headers])
for a,b in [('two_value','two_literal'),('two_name','two_name_literal'),('three_value','three_latest_literal'),('three_name','three_name_latest_literal')]:
 assert positive[a]==positive[b],(a,b)
for case in ('two_value','two_name','three_value','three_name'):
 assert positive[case]==positive['minimal_'+case],case
assert positive['three_value']==[1,7,8]
assert positive['three_name']==[1,7,8]
assert positive['three_starter_literal']==[2]
assert positive['three_name_starter_literal']==[2]
assert positive['two_value']==[3]
assert positive['two_name']==[2,3]
assert positive['two_missing_target']==positive['two_missing_starter']==[]
assert positive['fresh_value']==positive['fresh_name']==list(range(1,9))
with (root/'summary.tsv').open('w') as f:
 w=csv.writer(f,delimiter='\t');w.writerow(['case','transaction','hit','later','host_ids','header_readback']);w.writerows(rows)
print(f'PASS: {len(positive)} accepted configurations x 8 ordered transactions; one explicit expected load rejection; callback/final-retained ID/msg/data sequences equal for every accepted transaction.')
for case,indices in positive.items(): print(case,'hit transactions',indices)
