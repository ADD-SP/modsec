from pathlib import Path
import json,re,shlex
p=Path(__file__).resolve().parent
pairs=[]
for side in ['request','response']:
 for t in ['none','lowercase']:pairs.append((f'{side}-{t}.raw','expanded'))
for n in ['response','lower','request','request-lower']:pairs.append((f'original-{n}.conf.raw','original'))
pairs.append(('original-minimal.raw','original'))
def parse(file,kind,rust=False):
 rows=[];load=None;row=None
 for line in file.read_text().splitlines():
  if line.startswith(('LOAD ','load=')):load=line
  if line.startswith(('CASE ','case=')):
   row={'case':line.split(' ',1)[1] if line.startswith('CASE ') else line[5:],'stages':{},'logs':[],'tx':[]};rows.append(row)
  if row is None:continue
  if rust:
   m=re.fullmatch(r'P([1-5]) (.*)',line)
   if m:row['stages'][m[1]]='success-continue' if m[2]=='Ok(Continue)' else m[2]
   if line.startswith('TX '):row['tx'].append(line)
  else:
   names={'REQUEST':'1','REQUEST_BODY':'2','RESPONSE':'3','RESPONSE_BODY':'4','LOGGING':'5'}
   for n,v in re.findall(r'\b(REQUEST_BODY|RESPONSE_BODY|REQUEST|RESPONSE|LOGGING) ([0-9]+)',line):row['stages'][names[n]]='success-continue' if v=='1' else v
   m=re.fullmatch(r'p([1-5])=(.*)',line)
   if m:row['stages'][m[1]]='success-continue' if m[2]=='1' else m[2]
  if line.startswith('LOG '):
   v=shlex.split(line);row['logs'].append({'id':int(v[1]),'message':v[3],'data':v[5]})
  elif line.startswith('message='):
   rule,msg=line[8:].split(':',1);row['logs'].append({'id':int(rule),'message':msg,'data':''})
 return load,rows
allrows=[]
for n,k in pairs:
 nl,ns=parse(p/n,k);rl,rs=parse(p/('rust-'+n),k,True)
 assert len(ns)==len(rs)==(14 if k=='expanded' else 1 if n=='original-minimal.raw' else 10),(n,len(ns),len(rs))
 for a,b in zip(ns,rs):
  assert a['case']==b['case'];stage=a['stages']==b['stages'];logs=a['logs']==b['logs'];
  allrows.append({'fixture':n,'case':a['case'],'native_load':nl,'rust_load':rl,'stages_equal':stage,'logs_equal':logs,'native':a,'rust':b})
(p/'paired-normalized.json').write_text(json.dumps(allrows,indent=2)+'\n')
with (p/'paired-summary.tsv').open('w') as f:
 f.write('fixture\tcase\tstages_equal\tlogs_equal\tnative_summary\trust_summary\n')
 for r in allrows:
  summaries=lambda key:' || '.join(x['message'] if x['id']==976402 else x['data'] for x in r[key]['logs'] if x['id'] in [7101,976402])
  f.write('\t'.join([r['fixture'],r['case'],str(r['stages_equal']),str(r['logs_equal']),summaries('native'),summaries('rust')])+'\n')
print('total',len(allrows),'stages equal',sum(r['stages_equal'] for r in allrows),'logs equal',sum(r['logs_equal'] for r in allrows))
for n,k in pairs:
 group=[r for r in allrows if r['fixture']==n];print(n,'rows',len(group),'stage-equal',sum(r['stages_equal'] for r in group),'log-equal',sum(r['logs_equal'] for r in group))
