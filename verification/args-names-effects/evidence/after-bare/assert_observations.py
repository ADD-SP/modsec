from pathlib import Path
import json,sys
p=Path(__file__).resolve().parent;ep=sys.argv[1]
def rows(conf,engine,case):
 return [(x['id'],x['data']) for x in json.loads((p/f'{conf}.{ep}.normalized.json').read_text())[engine] if x['phase']=='final' and x['case']==case]
assert rows('duplicate','native','exact')==[(229101,'ARGS_NAMES:PeAcH=peach'),(229102,'5')]
assert rows('literal','native','exact')==[(229110,'ARGS_NAMES:PEACH=peach'),(229111,'ARGS_NAMES:PEACH')]
assert rows('literal','native','reverse')==[(229110,'ARGS_NAMES:Peach=peach')]
for engine in ['native']+(['rust'] if ep!='before' else []):
 for mode in ['bare','literal']:
  r=dict(rows('peach-'+mode,engine,'mixed'))
  query=['PeAcH','PEACH','peach'];body=['peACH','Peach']
  for rid,prefix,names in [(229202,'ARGS_NAMES',query),(229212,'ARGS_GET_NAMES',query),(229222,'ARGS_POST_NAMES',[]),(229232,'ARGS_NAMES',query+body),(229242,'ARGS_GET_NAMES',query),(229252,'ARGS_POST_NAMES',body)]:
   seq=names if mode=='bare' else list(reversed(names))
   assert r[rid]==str(len(seq))+'|seed'+''.join('/'+prefix+':'+x for x in seq),(engine,mode,rid,r[rid])
  assert r[229201]=='ARGS_NAMES:'+('peach' if mode=='bare' else 'PeAcH')+'=peach'
  assert r[229231]=='ARGS_NAMES:'+('Peach' if mode=='bare' else 'PeAcH')+'=peach'
  assert r[229251]=='ARGS_POST_NAMES:'+('Peach' if mode=='bare' else 'peACH')+'=peach'
if ep=='before':
 assert rows('duplicate','rust','exact')==[(229101,'ARGS_NAMES:PeAcH=peach'),(229103,'1')]
 assert rows('literal','rust','exact')==[(229110,'ARGS_NAMES:PeAcH=peach'),(229112,'ARGS_NAMES:PeAcH')]
else:
 for conf in ['duplicate','literal','peach-bare','peach-literal','lychee-bare','lychee-literal','peach-plain']:
  d=json.loads((p/f'{conf}.{ep}.normalized.json').read_text());assert d['native']==d['rust'],conf
print('Finite explicit observed postcondition assertions passed for '+ep)
