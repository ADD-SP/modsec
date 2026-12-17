import json
from pathlib import Path
p=Path(__file__).parent
def parse(name):
    cases={};case=tx=None
    for l in (p/name).read_text().splitlines():
        f=l.split('\t')
        if f[0]=='CASE':case=cases.setdefault(f[1],{'transactions':{}})
        elif f[0]=='LOAD':case['load']=f[1:]
        elif f[0]=='TX':tx=case['transactions'].setdefault(f[1],{'returns':{},'messages':[],'header_returns':[]})
        elif f[0]=='RETURN':tx['returns'][f[1]]=f[2]
        elif f[0]=='HEADER_RETURN':tx['header_returns'].append(f[1])
        elif f[0]=='KEY':tx['rust_only_key']=f[1]
        elif f[0]=='MSG':tx['messages'].append({'id':int(f[1]),'message':f[2],'logdata':f[3]})
    return cases
n=parse('native.raw.tsv');r=parse('rust-before.raw.tsv')
(p/'native.normalized.json').write_text(json.dumps(n,indent=2)+'\n')
(p/'rust-before.normalized.json').write_text(json.dumps(r,indent=2)+'\n')
summary=[]
for c in n:
    same=sum(n[c]['transactions'][t]['messages']==r[c]['transactions'][t]['messages'] for t in n[c]['transactions'])
    summary.append({'case':c,'paired_transactions':12,'equal_ordered_messages':same,'native_headers_success':sum(t['returns']['headers']=='1' for t in n[c]['transactions'].values()),'rust_headers_success':sum(t['returns']['headers']=='Ok(Continue)' for t in r[c]['transactions'].values())})
# Known-answer assertions are distinct from cross-engine equality.
assert len(n)==len(r)==5
assert all(c['load'][0]=='OK' for c in n.values())
assert all(c['load'][0]=='OK' for c in r.values())
for c in ('bare','prefix','mixed'):
    for t in r[c]['transactions'].values():assert 'InvalidMacro' in t['returns']['headers'] and 'PreviousExecutionFailed' in t['returns']['body']
    def last(t):return n[c]['transactions'][t]['messages'][-1]['logdata']
    assert last('quince-read')=='label=plum'
    assert last('fig-read')=='label='
    assert last('repeat-qf')==last('mixed-qf')==last('empty-first')=='label='
    assert last('repeat-fq')==last('mixed-fq')==last('empty-last')=='label=plum'
    assert last('absent-read')==last('empty-read')=='label=plum'
for c in ('literal','tx'):
    for t in n[c]['transactions']:
        assert n[c]['transactions'][t]['messages']==r[c]['transactions'][t]['messages']
        assert r[c]['transactions'][t]['returns']['headers']==r[c]['transactions'][t]['returns']['body']=='Ok(Continue)'
(p/'comparison-before.json').write_text(json.dumps({'author_evidence_not_independent':True,'summary':summary,'known_answer_assertions':'passed','scope':'connection, request URI setup, request-header evaluation and request-body evaluation; ordered retained rule messages after body'},indent=2)+'\n')
print(json.dumps(summary))
