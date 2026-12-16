#!/usr/bin/env python3
import pathlib,re,json,collections
out=pathlib.Path('/tmp/t1666-response-study/evidence'); result={}
for case in ['ordinary','zero','repeat','error']:
 result[case]={}
 for role in ['native','before','after']:
  data=(out/f'{case}.{role}.diagnostics').read_text(); stdout=(out/f'{case}.{role}.stdout').read_text(); rows=[]
  if role=='native':
   tx=phase=rule=None
   for line in data.splitlines():
    m=re.match(r'\[fruit-tx(\d+)\]',line)
    if m: tx=int(m[1])
    m=re.search(r'Starting phase (REQUEST_HEADERS|REQUEST_BODY|RESPONSE_HEADERS|RESPONSE_BODY)',line)
    if m: phase={'REQUEST_HEADERS':1,'REQUEST_BODY':2,'RESPONSE_HEADERS':3,'RESPONSE_BODY':4}[m[1]]
    m=re.search(r'\(Rule: (\d+)\) Executing operator',line)
    if m:rule=int(m[1])
    m=re.search(r'Rule returned ([01])\.',line)
    if m: rows.append([tx,phase,rule,m[1]=='1'])
  else:
   rows=[[int(t),int(p),int(r),b=='true'] for t,p,r,b in re.findall(r'transaction:(\d+) rule_evaluated:phase:(\d+):rule:(\d+):matched:(true|false)',data)]
  channels={}
  for channel in ['HOST','RETAIN']:
   channels[channel]=[[int(t),int(r)] for t,r in re.findall(r'^'+channel+r' tx=(\d+).*?rule=(\d+)',stdout,re.M)]
  result[case][role]={'rows':rows,'count':len(rows),'phase_counts':dict(collections.Counter(r[1] for r in rows)),'matched':sum(r[3] for r in rows),'channels':channels,'diagnostic_bytes':len(data.encode()),'calls':re.findall(r'^CALL .*',stdout,re.M)}
assert result['ordinary']['native']['rows']==result['ordinary']['after']['rows']
assert result['ordinary']['before']['rows']==[r for r in result['ordinary']['native']['rows'] if r[1]<=2]
for case in ['ordinary','zero']:
 assert result[case]['native']['channels']==result[case]['before']['channels']==result[case]['after']['channels']
for role in ['native','before','after']:
 assert result['zero'][role]['diagnostic_bytes']==0
 assert result['error'][role]['rows']==[]
assert result['repeat']['before']['rows']==result['ordinary']['before']['rows']
assert result['repeat']['after']['rows']==result['ordinary']['after']['rows']
(out/'normalized.json').write_text(json.dumps(result,indent=2)+'\n')
for case,roles in result.items():
 print(case, {role:{'outcomes':x['count'],'phases':x['phase_counts'],'matched':x['matched'],'callbacks':len(x['channels']['HOST']),'retained':len(x['channels']['RETAIN'])} for role,x in roles.items()})
