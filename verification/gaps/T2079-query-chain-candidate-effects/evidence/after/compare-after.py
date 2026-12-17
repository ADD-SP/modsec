from pathlib import Path
from collections import Counter
root=Path(__file__).parent
for sub in ['', 'phase2']:
    p=root/sub
    native=(p/'native.raw').read_text().splitlines()
    after=(p/'rust-after.raw').read_text().splitlines()
    before=(p/'rust.raw').read_text().splitlines()
    def records(lines):
        out={}; key=None
        for line in lines:
            f=line.split('\t')
            if f[0]=='TX': key=tuple(f[1:]); out[key]=[]
            elif f[0] in ['HEADER_MSG','RETAINED_MSG']: out[key].append(line)
        return out
    n,a,b=map(records,[native,after,before])
    assert n.keys()==a.keys()==b.keys()
    diffs=[k for k in n if n[k]!=a[k]]
    before_diffs=[k for k in n if n[k]!=b[k]]
    print(f'{sub or "body_off"}: transactions={len(n)} after_message_mismatches={len(diffs)} before_message_mismatches={len(before_diffs)}')
    for k in diffs: print('MISMATCH',k,n[k],a[k])
    assert not diffs
    for name,lines in [('native',native),('rust-after',after)]:
        print(name, 'loads=',[x for x in lines if x.startswith('LOAD\t')], 'returns=',dict(Counter(x for x in lines if x.startswith('RETURN\t'))))
        print(name,'messages=',dict(Counter(tuple(x.split('\t')[:3]) for x in lines if x.startswith(('HEADER_MSG\t','RETAINED_MSG\t')))))
    print('RUST_AFTER_TXGET',dict(Counter(x for x in after if x.startswith('TXGET\t'))))
