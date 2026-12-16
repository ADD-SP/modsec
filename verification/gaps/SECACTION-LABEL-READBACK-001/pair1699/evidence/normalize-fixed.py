import json, re
from pathlib import Path
R=Path(__file__).resolve().parent
base=json.loads((R/'normalized.json').read_text())
common={'label','effect','meta','sourceid','order','readback'}
def parse(path):
    out={'load':not ('LOAD rejected' in path.read_text() or 'LOAD -1' in path.read_text()),'transactions':[]}
    tx=call=None
    for line in path.read_text().splitlines():
        if line.startswith('FRESH retained='):
            tx={'fresh_retained':int(line.split('=')[1]),'fresh_vars':{},'calls':[]};out['transactions'].append(tx)
        elif line.startswith('FRESHVAR '):
            _,key,state,*val=line.split(' ',3)
            if key in common:tx['fresh_vars'][key]=json.loads(val[0]) if state=='present' else None
        elif line.startswith('CALL ') and line.endswith(' BEGIN'):
            call={'retained':[],'vars':{}};tx['calls'].append(call)
        elif line.startswith('RETURN '):call['return']=line[7:]
        elif line.startswith('RETAINED '):
            m=re.fullmatch(r'RETAINED (\d+) id=(\d+) msg=("(?:\\.|[^"\\])*") data=("(?:\\.|[^"\\])*")',line)
            if not m:raise ValueError(line)
            call['retained'].append([int(m[1]),int(m[2]),json.loads(m[3]),json.loads(m[4])])
        elif line.startswith('TXVAR '):
            _,key,state,*val=line.split(' ',3)
            if key in common:call['vars'][key]=json.loads(val[0]) if state=='present' else None
    return out
rows=[]
for name,row in sorted(base.items()):
    actual=parse(R/'raw-fixed'/f'{name}.txt'); native=row['native']
    accepted=actual['load'] and native['load']
    if actual['load'] != native['load']: status='LOAD_MISMATCH'
    elif not accepted: status='both-reject'
    else:
        nt=native['transactions'][0]['calls'][0]; ft=actual['transactions'][0]['calls'][0]
        status='equal' if nt['retained']==ft['retained'] and nt['vars']==ft['vars'] else 'diff'
    rows.append((name,status))
(R/'fixed-comparison.tsv').write_text('case\tfirst-call-retained-and-tx\n'+'\n'.join(f'{a}\t{b}' for a,b in rows)+'\n')
from collections import Counter
print('cases',len(rows),'counts',dict(Counter(s for _,s in rows)))
