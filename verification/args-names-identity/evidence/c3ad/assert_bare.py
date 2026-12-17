from pathlib import Path
import json
p=Path(__file__).resolve().parent
for fixture,mixed,upper,lower,base in [('matrix','RamBuTan','RAMBUTAN','rambutan',225000),('altered','LyChEe','LYCHEE','lychee',226000)]:
 for side in ['native','after']:
  rows=json.loads((p/f'{fixture}.{side}.normalized.json').read_text())['records']
  def get(tx,rid):
   return next(x['logdata'] for x in rows if x['tx']==tx and x['snapshot']=='final' and x['rule']==base+rid)
  for tx,last,first in [('upper-mixed-lower',lower,upper),('lower-mixed-upper',upper,lower)]:
   for rid,coll,want in [(9,'ARGS_NAMES',last),(81,'ARGS_GET_NAMES',last),(21,'ARGS_NAMES',first),(165,'ARGS_POST_NAMES',first)]:
    assert get(tx,rid)==f'{coll}:{want}={lower}',(fixture,side,tx,rid,get(tx,rid))
    offset={mixed:2,upper:3,lower:4}
    assert get(tx,rid+offset[want]).endswith('='+coll+':'+want)
   for rid,coll in [(27,'ARGS_NAMES'),(99,'ARGS_GET_NAMES'),(183,'ARGS_POST_NAMES')]:
    assert get(tx,rid)==f'{coll}:{mixed}={mixed}'
  assert all(not (145<=x['rule']-base<=216) for x in rows if x['snapshot']=='p1')
  print(f'{fixture}.{side}: bare last-successful identity, exact later TX, reversed phases, middle-only no-transform and POST visibility PASS')
