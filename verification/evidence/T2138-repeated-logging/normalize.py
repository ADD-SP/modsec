from pathlib import Path
import re,json
p=Path(__file__).resolve().parent
modes=['Off','On','RelevantOnly','Absent']; ids=[x.split('\t')[0] for x in (p/'inputs.tsv').read_text().splitlines()]
def observations(path):
 d={}
 for line in path.read_text().splitlines():
  f=line.split('\t')
  if f[0]=='CALL': d[(f[1],int(f[2]))]={'result':f[3],'count':int(f[4]),'messages':[],**({'view':f[5]=='true','audit_decision':f[6]} if len(f)>5 else {})}
  if f[0]=='MSG': d[(f[1],int(f[2]))]['messages'].append(f[3:])
 return d
def physical(path,id):
 raw=path.read_text(); records=[]
 # Require exact completed A/Z sections, preserve record order and supplied identity.
 for match in re.finditer(r'^---([^\n]+)---A--\n(.*?)^---\1---Z--\n',raw,re.M|re.S):
  body=match[2]; a=body.splitlines()[0]; identity=a.split('] ',1)[1].split()[0]
  if identity!=id:continue
  msgs=[list(m) for m in re.findall(r'\[id "(\d+)"\].*?\[msg "([^"]*)"\] \[data "([^"]*)"\]',body)]
  records.append({'identity':identity,'messages':msgs})
 return records
out=[]; assertions=[]
for mode in modes:
 n=observations(p/f'native-{mode}.out'); r=observations(p/f'before-{mode}-repeat.out'); legacy=observations(p/f'before-{mode}-default.out')
 assert len(n)==len(r)==len(legacy)==24
 for id in ids:
  row={'mode':mode,'identity':id,'calls':[]}; prev=0
  for call in range(1,4):
   key=(id,call); recs=physical(p/f'native-{mode}-{id}-{call}.audit',id)
   same=n[key]['messages']==r[key]['messages']
   if id!='pear-f': assert same,(mode,key)
   else: assert n[key]['messages']==[] and [m[0] for m in r[key]['messages']]==['96404']*call
   assert n[key]['count']==len(n[key]['messages']) and r[key]['count']==len(r[key]['messages'])
   assert legacy[key]['messages']==legacy[(id,1)]['messages']
   for record in recs: assert record['identity']==id
   if len(recs)>prev:
    # Selected physical H is public messages minus noauditlog pear messages.
    assert recs[-1]['messages']==[m for m in n[key]['messages'] if m[0]!='96404']
   row['calls'].append({'call':call,'native':n[key],'rust_before':r[key],'legacy_before':legacy[key],'native_physical_count':len(recs),'native_new_records':len(recs)-prev,'native_physical_records':recs,'ordered_message_equal':same})
   prev=len(recs)
  out.append(row)
 for scheme in ['repeat','default']:
  lines=(p/f'before-{mode}-{scheme}.out').read_text().splitlines()
  assert sum(x.startswith('EARLY\t') and x.endswith('\ttrue') for x in lines)==8
  assert sum(x.startswith('READ\t') and '\ttrue\ttrue\t' in x for x in lines)==24
assertions=['84/84 ordinary repeat/native ordered message snapshots equal; 12 pear noauditlog snapshots differ (native container empty, Rust retains messages)','96/96 legacy snapshots equal their first call','64/64 early Rust calls return typed State error','192/192 readback/identity checks true','all emitted physical records retain supplied identity; latest H equals retained native messages excluding noauditlog']
(p/'normalized-before.json').write_text(json.dumps({'assertions':assertions,'rows':out},indent=2)+'\n')
print('\n'.join(assertions))
for row in out:
 print(row['mode'],row['identity'],'messages='+str([x['native']['count'] for x in row['calls']]),'native_records='+str([x['native_physical_count'] for x in row['calls']]),'rust_views='+str([x['rust_before']['view'] for x in row['calls']]))
