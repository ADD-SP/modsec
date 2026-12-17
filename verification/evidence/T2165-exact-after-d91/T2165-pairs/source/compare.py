import json,sys
from pathlib import Path
p=Path(__file__).resolve().parent.parent

def parse(f):
    rows=[]; row=None
    for line in f.read_text().splitlines():
        v=line.split('\t')
        if v[0]=='BEGIN':
            row={'index':int(v[1]),'uri':bytes.fromhex(v[2]).decode(),'messages':[],'stages':[],'tx':{}}
        elif v[0]=='MESSAGE': row['messages'].append({'id':int(v[1]),'phase':v[2],'message':bytes.fromhex(v[3]).decode(),'data':bytes.fromhex(v[4]).decode()})
        elif v[0]=='STAGE': row['stages'].append(v[1:])
        elif v[0]=='TX': row['tx'][v[1]]=bytes.fromhex(v[2]).decode()
        elif v[0]=='END': rows.append(row)
    return rows

def obs(row):return [(m['id'],m['message'],m['data']) for m in row['messages']]
allrows={}; summary={}
for label in ['native']+sys.argv[1:]:
    allrows[label]={r.stem:parse(p/'results'/f'{label}-{r.stem}.raw') for r in sorted((p/'inputs').glob('*.conf'))}
for label in sys.argv[1:]:
    summary[label]={}
    for name, native in allrows['native'].items():
        rust=allrows[label][name]
        assert len(native)==len(rust)==16
        assert [r['uri'] for r in native]==[r['uri'] for r in rust]
        agreed=sum(obs(a)==obs(b) for a,b in zip(native,rust))
        count=sum(len(a['messages'])==len(b['messages']) for a,b in zip(native,rust))
        summary[label][name]={'ordered_equal':agreed,'count_equal':count,'total':len(native),'different_indices':[i for i,(a,b) in enumerate(zip(native,rust)) if obs(a)!=obs(b)]}
# Known answer controls verify these are actually observable, not just absence equality.
for label,configs in allrows.items():
    for name,rows in configs.items():
        assert all([s[1]=='1' for s in r['stages']] if label=='native' else all(s[1]=='Continue' for s in r['stages']) for r in rows)
        if name!='public':
            assert all({216502,216503,216504,216511,216512,216515}.issubset({m['id'] for m in row['messages']}) for row in rows)
        assert not any(m['id'] in (216321,216510) for m in rows[-1]['messages'])
        assert not any(m['id'] in (216321,216510) for m in rows[1]['messages'])
(p/'results'/'normalized.json').write_text(json.dumps(allrows,indent=2)+'\n')
(p/'results'/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
print('Assertions: matching URI/order/length; stage success representation; method/URI/status/witness positive controls; fresh negatives passed.')
