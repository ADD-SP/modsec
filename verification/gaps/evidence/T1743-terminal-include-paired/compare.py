#!/usr/bin/env python3
"""Lossless paired observation; comparisons do not suppress mismatches."""
from pathlib import Path
from collections import defaultdict, Counter
import sys,json
base=Path(__file__).resolve().parent
native=Path(sys.argv[1])
def rows(p): return [s.split('\t') for s in p.read_text().splitlines()]
nr=rows(native)
by_n=defaultdict(list)
for r in nr:
    if r[0]!='VERSION': by_n[r[1]].append(r)
def b(s): return b'' if s=='ABSENT' else bytes.fromhex(s)
def sig(r,kind):
    i=4 if kind=='HOST' else 5
    return r[i], b(r[i+1]), b(r[i+2])
def show(x):
    if isinstance(x,bytes): return x.hex()
    if isinstance(x,(list,tuple)): return [show(v) for v in x]
    return x
out={}
for version in ['before','after']:
    rr=rows(base/(version+'.stdout')); by_r=defaultdict(list)
    for r in rr: by_r[r[1]].append(r)
    assert set(by_r)==set(by_n)
    findings=[]; counts=Counter(); freshness=[]; assertions=[]
    with (base/(version+'.comparison.tsv')).open('w') as f:
        f.write('case\tnative_label_hex\trust_label_hex\tlabel_equal\thost_equal_all_three\tretained_equal_all_three\torigin_equal\tstage_ok\tfresh\n')
        for name,ng in by_n.items():
            rg=by_r[name]
            if name.startswith('unknown-'):
                assert sum(r[0]=='ERROR' for r in rg)==1
                assert not any(r[0]=='STAGE' for r in rg)
                counts['rejected']+=1
                if name.endswith('-memory'):
                    er=next(r for r in rg if r[0]=='ERROR')
                    assert er[3:7]==['Load','Unsupported','2','None']
                else:
                    er=next(r for r in rg if r[0]=='TYPED')
                    assert er[2]=='RuleAt' and er[4:]==['Unsupported','2','None']
                    assert Path(bytes.fromhex(er[3]).decode()).name=='unknown-fruit-action.conf'

                assertions.append((name,[r for r in rg if r[0] in ('TYPED','ERROR')]))
                continue
            assert any(r[0]=='LOAD' for r in rg), (name,rg)
            counts['accepted']+=1
            for source in (r for r in rg if r[0]=='SOURCE'):
                path=Path(bytes.fromhex(source[4]).decode())
                assert path.is_relative_to('/tmp/t1743-native-study/fixtures')
                assert bytes.fromhex(source[5])==path.read_bytes(), (name,path)
            nmeta={r[4]:r[5] for r in ng if r[0]=='META' and r[2]=='0'}
            rmeta={r[2]:r[3] for r in rg if r[0]=='META'}
            assert set(nmeta)==set(rmeta),(name,nmeta,rmeta)
            assert all(nmeta[k]==rmeta[k] for k in nmeta if k not in ('91305','91405')),(name,nmeta,rmeta)
            nlabel=next(r[5] for r in ng if r[0]=='META' and r[4] in ('91305','91405'))
            rlabel=next(r[3] for r in rg if r[0]=='META' and r[2] in ('91305','91405'))
            comparisons={'label':nlabel==rlabel,'host':True,'retained':True,'origin':True,'stage':True,'fresh':True}
            detail=[]
            for tx in ['0','1','2']:
                for kind in ['HOST','RETAINED']:
                    nn=[r for r in ng if r[0]==kind and r[2]==tx and (kind=='HOST' or r[3]=='body')]
                    rs=[r for r in rg if r[0]==kind and r[2]==tx and (kind=='HOST' or r[3]=='body')]
                    ns=[sig(r,kind) for r in nn]; ss=[sig(r,kind) for r in rs]
                    if ns!=ss:
                        comparisons[kind.lower()]=False
                        detail.append({'tx':tx,'kind':kind,'native':show(ns),'rust':show(ss)})
                    if kind=='RETAINED' and not name.endswith('-memory'):
                        comparisons['origin'] &= [r[8:] for r in nn]==[r[8:] for r in rs]
                stages=[r for r in rg if r[0]=='STAGE' and r[2]==tx]
                comparisons['stage'] &= [r[3] for r in stages]==['connection','headers','body'] and all(r[4]=='Continue' for r in stages)
                # Direct TX readback expected from native's real later rule logdata, not parser metadata.
                rich=name.startswith(('rich-','complete-'))
                txreads=[r for r in rg if r[0]=='TXREAD' and r[2]==tx]
                expected=b'-fig' if tx=='1' else b'apricot-fig-pluot'
                assert len(txreads)==2
                assert all(b(r[4])==(expected if rich else b'') for r in txreads),(name,tx,txreads)
            for kind in ['HOST','RETAINED','TXREAD','ASSIGN']:
                comparisons['fresh'] &= [r[3:] for r in rg if r[0]==kind and r[2]=='0']==[r[3:] for r in rg if r[0]==kind and r[2]=='2']
            for k,v in comparisons.items(): counts[k+'_equal' if v else k+'_different']+=1
            f.write('\t'.join([name,nlabel,rlabel]+[str(comparisons[k]) for k in ['label','host','retained','origin','stage','fresh']])+'\n')
            if not all(comparisons.values()):findings.append({'case':name,'checks':comparisons,'details':detail})
    (base/(version+'.differences.json')).write_text(json.dumps(findings,indent=2)+'\n')
    (base/(version+'.errors.json')).write_text(json.dumps(assertions,indent=2)+'\n')
    out[version]=dict(counts)
    print(version,dict(counts))
    assert counts['accepted']==72 and counts['rejected']==5
    assert counts['stage_equal']==72 and counts['fresh_equal']==72
(base/'summary.json').write_text(json.dumps(out,indent=2)+'\n')
print('PASS consumer completeness, typed rejection presence, stage sequence, direct TX readbacks and freshness; compatibility differences are listed, NOT counted as passed.')
