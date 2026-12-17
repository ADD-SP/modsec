from pathlib import Path
import json,sys
p=Path(__file__).resolve().parent
endpoint=sys.argv[1] if len(sys.argv)>1 else 'before'
results=[]
for fixture in sorted((p/'fixtures').glob('*.conf')):
 n=fixture.stem
 update=n not in ('no_update','case_key','unmatched_key')
 label='berry.note' if n=='altered_dot' else 'citrus_7' if n=='altered_digit' else 'fruit added' if n=='quoted_space' else 'fruit-added'
 for kind in ('native',endpoint):
  raw=(p/'raw'/f'{kind}-{n}.tsv').read_text()
  if 'LOAD\tOK' not in raw: continue
  msgs=[line.split('\t')[1:] for line in raw.splitlines() if line.startswith('MSG\t')]
  for tx in ['added','original','both','miss','empty','altered_value','wrong_method','fresh']:
   matched=tx in ('original','both') or update and tx in ('added','wrong_method')
   count=(2 if update else 1) if tx=='both' else int(matched)
   name='ARGS_GET:added' if update and tx!='original' and matched else 'ARGS_GET:original' if matched else 'empty'
   for phase in (1,2):
    expected=[]
    if tx!='wrong_method': expected=[('223702','method-control',''),('223703','uri-control','')]
    if matched: expected.append(('223704',label,f'{name}=PEAR'))
    if phase==2: expected.append(('223705','later',f'hits={count};saved={name}'))
    actual=[tuple(x[3:]) for x in msgs if x[:2]==[tx,str(phase)]]
    assert actual==expected,(kind,n,tx,phase,actual,expected)
  results.append({'endpoint':kind,'fixture':n,'asserted_snapshots':16,'outcome':'pass'})
(p/f'assertions-{endpoint}.json').write_text(json.dumps(results,indent=2)+'\n')
print(f'{len(results)} loaded endpoint/configuration assertions passed, {16*len(results)} snapshots')
