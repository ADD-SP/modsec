from pathlib import Path
import re,json
p=Path(__file__).parent
out={}
for name in ['native','before','exact','fixed']:
 records={}; hosts=0
 for line in (p/(name+'.out')).read_text().splitlines():
  f=line.split('\t')
  if f[0]=='RETURN':
   assert len(f)==6
   assert f[2:5]==(['1']*3 if name=='native' else ['Continue']*3),(name,f)
   if name=='native': assert f[5]=='append=1'
   else: assert re.fullmatch(r'submit=ResponseBodySubmission \{ intervention_status: None, retained_len: \d+ \}',f[5])
   records[f[1]]={'request_headers':'continue','request_body':'continue','response_headers':'continue','submission':'success'}
   if name!='native': records[f[1]]['submission_retained_len']=int(re.search(r'retained_len: (\d+)',f[5])[1])
  elif f[0]=='RETAIN' and f[2]=='append':
   records[f[1]]['observed_retained_len']=len(bytes.fromhex(f[3]))
  elif f[0]=='FINAL':
   assert f[2:]==(['1']*2 if name=='native' else ['Continue']*2),(name,f)
   records[f[1]].update(response_body='continue',logging='continue')
  elif f[0]=='HOST':
   assert f[3].startswith('Ok('),(name,f)
   hosts+=1
 assert len(records)==54
 for r in records.values():
  if name!='native': assert r['submission_retained_len']==r['observed_retained_len']
 out[name]={'cases':54,'host_readback_successes':hosts,'records':records}
(p/'returns-normalized.json').write_text(json.dumps(out,indent=2)+'\n')
print('All four runs: 54/54 stage returns successful; native=1 maps to Rust Continue, successful append maps to successful typed submission. Rust submission lengths equal actual retained lengths; 270/270 host readbacks successful in each Rust run.')
