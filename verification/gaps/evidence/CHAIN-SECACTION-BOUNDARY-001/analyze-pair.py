from pathlib import Path
import re,json
root=Path(__file__).resolve().parent

def observations(p):
 t=p.read_text(); out={'accepted':not ('load=rejected' in t or re.search(r'load=-',t)), 'groups':[], 'transactions':[]}
 for line in t.splitlines():
  if line.startswith('group phase='):
   g=re.search(r'phase=(\d+) id=(\d+) members=(\d+)',line); phase,rid,n=map(int,g.groups()); out['groups'].append([phase-1,rid,n])
  if line.startswith('group EnrolledRule'):
   phase=int(re.search(r'phase: (\d+)',line)[1]);rid=re.search(r'declared_id: Some\((\d+)\)',line); n=int(re.search(r'member_count: (\d+)',line)[1]);out['groups'].append([phase,int(rid[1]) if rid else 0,n])
  if line.startswith('tx='):out['transactions'].append({'phase1':[],'phase2':[]})
  if 'snapshot=phase1' in line: stage='phase1'
  if 'snapshot=phase2' in line: stage='phase2'
  if line.startswith(' message '):out['transactions'][-1][stage].append(line.strip())
 return out
results=[]
for f in sorted((root/'action-boundary-native/fixtures').glob('*.conf')):
 native=observations(root/'native-paired-raw'/f'{f.name}.file.txt')
 row={'fixture':f.name,'native':native}
 for rev in ['before','after']:
  r=observations(root/'rust-raw'/f'{f.name}.{rev}.file.txt'); row[rev]=r
  row[rev+'_matches_native']=r==native
  text=observations(root/'rust-raw'/f'{f.name}.{rev}.text.txt');row[rev+'_file_text_agree']=r==text
 results.append(row)
(root/'paired-summary.json').write_text(json.dumps(results,indent=2)+'\n')
for r in results:print(r['fixture'],'native',r['native']['accepted'],'before',r['before']['accepted'],'after',r['after']['accepted'],'before_equal',r['before_matches_native'],'after_equal',r['after_matches_native'],'file_text',r['before_file_text_agree'],r['after_file_text_agree'])
