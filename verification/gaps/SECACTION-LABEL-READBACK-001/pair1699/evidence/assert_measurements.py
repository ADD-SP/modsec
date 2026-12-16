import json
from pathlib import Path
R=Path(__file__).resolve().parent
x=json.loads((R/'normalized.json').read_text())
assert len(x)==228
assert sum(v['current']['load'] for v in x.values())==192
assert all(v['current']==v['prior'] for v in x.values())
assert all(v['native']['load']==v['current']['load'] for v in x.values())
assert all(line.endswith('\t0') for line in (R/'statuses.tsv').read_text().splitlines())
def first(n,k):return x[n][k]['transactions'][0]['calls'][0]
for n in ['min-none','min-after']:
 assert first(n,'native')['retained']==[]
 assert first(n,'current')['retained']==[[0,977201,'','']]
for n in ['reconstructed-large-'+u for u in ['none','before','after','split']]:
 expected=[[0,977202,'present','picked=[]'],[1,977203,'empty',''],[2,977205,'seed-control','']]
 assert first(n,'native')['retained']==expected
 assert first(n,'current')['retained']==[[0,977201,'','kept=[]']]+[[i+1,*row[1:]] for i,row in enumerate(expected)]
 assert first(n,'native')['vars']==first(n,'current')['vars']
for state in ['absent','empty','apple']:
 for update in ['none','constant','bare','wrapped']:
  for template in ['bare','prefix','suffix','repeat','mixed']:
   n=f'{state}-{template}-action-{update}'
   for k in ['native','current','prior']:
    c=first(n,k)
    assert c['vars']['effect']=='plum'
    assert c['vars']['order']=='peach-plum'
    if state=='absent':assert c['vars']['label'] is None
    if state=='empty':assert c['vars']['label']==''
    if state=='apple':assert c['vars']['label']=='apple'
   native_source=[m[2:] for m in first(n,'native')['retained'] if m[1]==94001]
   current_source=[m[2:] for m in first(n,'current')['retained'] if m[1]==94001]
   if state=='absent' and template in ['bare','repeat','mixed']:
    assert native_source==[] and current_source==[['','src=;id=;label=']]
   else:assert native_source==current_source
for row in x.values():
 if not row['current']['load']:continue
 for k in ['native','current','prior']:
  for tx in row[k]['transactions']:
   assert tx['fresh_retained']==0
   assert all(v is None for v in tx['fresh_vars'].values())
   assert len(tx['calls'])==2
   for call in tx['calls']:assert call['return']==('1' if k=='native' else 'Continue')
print('PASS: 228 load outcomes, 192 accepted, all actual current/prior rows identical; missing residuals, TX effects, declared controls, fresh state and successful phase returns retained.')
