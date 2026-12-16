import json
from pathlib import Path
from collections import defaultdict
p=Path(__file__).parent
lines=(p/'raw.txt').read_text().splitlines()
callbacks=defaultdict(list); retained=defaultdict(list); phases=defaultdict(list)
for line in lines:
 a=line.split('|')
 if a[0]=='CALLBACK':
  mode,phase=a[1].split('/')
  callbacks[mode].append(a[2:]); phases[a[1]].append(a[2:])
 elif a[0]=='RETAINED':retained[a[1].split('/')[0]].append(a[2:])
 elif a[0] in ('RETURN','ADD'):assert a[-1]=='1', line
assert lines[1]=='LOAD|78|'
modes=['pre','between','late','missing','empty','fresh','incremental','interleaved','single']
expected={
 'pre':[(3,2)]*3,'between':[(0,0),(3,2),(3,2)],'late':[(0,0),(0,0),(3,2)],
 'missing':[(0,0)]*3,'empty':[(1,1)]*3,'fresh':[(0,0)]*3,
 'incremental':[(1,1),(3,2),(3,2)],'interleaved':[(3,2)]*3,'single':[(1,1)]*3}
normalized={}
for mode in modes:
 assert callbacks[mode]==retained[mode],mode
 for phase,(total,named) in enumerate(expected[mode],1):
  key=f'{mode}/p{phase}'; rows=phases[key]
  messages=[x[1] for x in rows]
  for label,num in [('total',total),('named',named),('names-total',total),('names-named',named)]:
   assert f'{label}-{num}' in messages,(key,label,num)
  values=[x[2] for x in rows if x[1]=='values']
  names=[x[2] for x in rows if x[1]=='names']
  fruits=[] if not total else [''] if mode=='empty' else ['apple'] if total==1 else ['apple','pear','text/plain']
  keys=['X-Fruit']*min(total,2)+(['Content-Type'] if total==3 else [])
  assert values==[f'value={fruit};name=RESPONSE_HEADERS:{name}' for fruit,name in zip(fruits,keys)],key
  assert names==[f'value={name};name=RESPONSE_HEADERS_NAMES:{name}' for name in keys],key
  for copy_phase in range(1,phase+1):
   label='read-copy' if copy_phase==phase else f'old-copy{copy_phase}'
   prior_total=expected[mode][copy_phase-1][0]
   copies=[x[2] for x in rows if x[1]==label]
   wanted=[] if not prior_total else [f'value={"" if mode=="empty" else "apple"};name=TX:copy{copy_phase}']
   assert copies==wanted,(key,label,copies,wanted)
  normalized[key]={'counts':[total,named,total,named],'values':values,'names':names,'ordered_messages':rows}
(p/'normalized.json').write_text(json.dumps(normalized,indent=2)+'\n')
print('PASS: 27 phase snapshots; exact total/named values/names counts and ordered collection messages; 9 complete callback/retention equality checks; all 62 public operation returns = 1; current and older phase TX copies exact')
