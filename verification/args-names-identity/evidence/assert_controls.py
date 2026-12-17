from pathlib import Path
import json,sys
p=Path(__file__).resolve().parent
out=[]
for fixture,mixed,upper,lower,base in [('matrix','RamBuTan','RAMBUTAN','rambutan',225000),('altered','LyChEe','LYCHEE','lychee',226000)]:
 for side in ['native']+sys.argv[1:]:
  rows=json.loads((p/f'{fixture}.{side}.normalized.json').read_text())['records']
  def get(tx,rid):
   return next(x['logdata'] for x in rows if x['tx']==tx and x['snapshot']=='final' and x['rule']==base+rid)
  if side=='native' or side=='after':
   # Direct identity plus real later exact TX witness. Bare phase1 last, literal first successful.
   for tx,last,first in [('upper-mixed-lower',lower,upper),('lower-mixed-upper',upper,lower)]:
    for bare,literal,coll in [(9,33,'ARGS_NAMES'),(81,105,'ARGS_GET_NAMES')]:
     assert get(tx,bare)==f'{coll}:{last}={lower}'
     assert get(tx,literal)==f'{coll}:{first}={lower}'
     # Exact witness IDs are direct+2/3/4 for mixed/upper/lower respectively.
     offset={mixed:2,upper:3,lower:4}
     assert get(tx,bare+offset[last]).endswith('='+coll+':'+last)
     assert get(tx,literal+offset[first]).endswith('='+coll+':'+first)
    # Body intentionally reversed, so phase2 combined and POST bare last follows body.
    for bare,literal,coll in [(21,45,'ARGS_NAMES'),(165,189,'ARGS_POST_NAMES')]:
     assert get(tx,bare)==f'{coll}:{first}={lower}'
     # Combined literal retains first successful query, POST literal first successful body.
     want=first if coll=='ARGS_NAMES' else last
     assert get(tx,literal)==f'{coll}:{want}={lower}'
    # No transform skips nonmatching uppercase/lowercase before/after middle mixed.
    for rid,coll in [(27,'ARGS_NAMES'),(99,'ARGS_GET_NAMES'),(183,'ARGS_POST_NAMES')]:
     assert get(tx,rid)==f'{coll}:{mixed}={mixed}'
   # POST names cannot match before request-body phase, including body-only input.
   assert all(not (145<=x['rule']-base<=216) for x in rows if x['snapshot']=='p1')
   out.append(f'{fixture}.{side}: mirrored bare-last/literal-first-successful direct and exact TX witnesses, no-transform middle-match, phase visibility PASS')
(p/'control-assertions.txt').write_text('\n'.join(out)+'\n')
print('\n'.join(out))
