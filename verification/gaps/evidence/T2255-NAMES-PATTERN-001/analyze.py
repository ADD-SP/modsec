from pathlib import Path
import json,sys
from urllib.parse import parse_qsl,urlsplit
p=Path(__file__).resolve().parent;stage=sys.argv[1];out=p/stage
cases=json.loads((p/'cases.json').read_text());summary=[];checks=[];normal={}
for case,cfg,inputs in cases:
 uris=(p/inputs).read_text().splitlines(); data={}
 for side in ['native','rust']:
  text=(out/(case+'.'+side+'.stdout')).read_text();rows=[line.split('\t')[1:] for line in text.splitlines() if line.startswith('OBS\t')]
  txs=[[r[1:] for r in rows if int(r[0])==i] for i in range(len(uris))]
  normal[case+'.'+side]=txs;data[side]=txs
  assert ('LOAD accepted' in text if side=='rust' else 'errors=\n' in text)
  err=(out/(case+'.'+side+'.stderr')).read_text().splitlines()
  assert all(x.startswith('Server log callback is not set -- ') for x in err) if side=='native' else not err
  for i,t in enumerate(txs):
   assert [r[2] for r in t[:2]]==['known-method','known-uri']
   assert sum(r[2]=='later' for r in t)==1
  returns=[line.split()[-1] for line in text.splitlines() if line.startswith('RETURN ')]
  assert all(x==('1' if side=='native' else 'Continue') for x in returns)
 def datum(t,msg):return next((r[3] for r in t if r[2]==msg),None)
 exact=count=projection=0
 for i,uri in enumerate(uris):
  n,r=data['native'][i],data['rust'][i];exact+=n==r
  nc=datum(n,'count').split('|')[0];rc=datum(r,'count').split('|')[0];count+=nc==rc
  # Limited behavioral projection excludes only matched-name metadata, never used as full equality.
  def proj(t):
   return [(x[0],x[1],x[2],x[3].split('|')[0] if x[2] in ['count','fruit'] else '|'.join(x[3].split('|')[:3]) if x[2]=='later' else x[3]) for x in t]
  projection+=proj(n)==proj(r)
  key='basket' if case.startswith('altered-') else 'hamper';mixed='BaSkEt' if key=='basket' else 'HaMpEr'
  pairs=parse_qsl(urlsplit(uri).query,keep_blank_values=True)
  selected=[(k,v) for k,v in pairs if (k==key if 'reset-lower' in case else k==mixed if 'reset-mixed' in case else k.lower()==key)]
  expected=len(selected)
  assert int(nc)==expected,(case,i,'native count',nc,expected)
  expected_hits=sum(v=='APRICOT' for k,v in selected) if case=='values' else expected
  later=datum(n,'later').split('|')
  assert later[:2]==[str(expected),str(expected_hits)],(case,i,later,expected,expected_hits)
  checks.append({'case':case,'tx':i,'uri':uri,'native_count_assertion':True,'native_hits_assertion':True,'full_equal':n==r,'count_equal':nc==rc,'limited_projection_equal':proj(n)==proj(r)})
 summary.append({'case':case,'transactions':len(uris),'exact_ordered_stream_equal':exact,'numeric_count_equal':count,'limited_projection_equal':projection})
(out/'normalized.json').write_text(json.dumps(normal,indent=2)+'\n');(out/'assertions.json').write_text(json.dumps(checks,indent=2)+'\n');(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(stage,'paired tx',len(checks),'native count/hit assertions',2*len(checks),'known method/URI/final witnesses checked both; exact',sum(x['exact_ordered_stream_equal'] for x in summary),'count',sum(x['numeric_count_equal'] for x in summary),'limited',sum(x['limited_projection_equal'] for x in summary))
for x in summary:print(x)
