from pathlib import Path
import json
p=Path(__file__).parent/'raw'
def parse(path):
    cases={}; case=None;tx=None
    for l in path.read_text().splitlines():
        f=l.split('\t')
        if f[0]=='CASE':
            case={'load':None,'transactions':[]};cases[f[1]]=case
        elif f[0]=='LOAD':
            case['load']=f[1];case['load_raw']='\t'.join(f[2:])
        elif f[0]=='TX':
            tx={'index':int(f[1]),'label':f[2],'messages':[],'returns':[]};case['transactions'].append(tx)
        elif f[0]=='MESSAGE':
            tx['messages'].append([int(f[1]),bytes.fromhex(f[2]).decode(),bytes.fromhex(f[3]).decode()])
        elif f[0]=='RETURN':
            tx['returns'].append(f[1:])
    return cases
data={f'{rev}.{client}':parse(p/f'{rev}.{client}.stdout') for rev in ('before','after') for client in ('rust','native')}
(p/'normalized.json').write_text(json.dumps(data,indent=2)+'\n')
for name in data['after.rust']:
    b=data['before.rust'][name]; a=data['after.rust'][name]; n=data['after.native'][name]
    same=(a['load']==n['load'] and [t['messages'] for t in a['transactions']]==[t['messages'] for t in n['transactions']])
    print(f"{name}: before-rust={b['load']} after-rust={a['load']} native={n['load']} after-paired={'MATCH' if same else 'DIFFER'} rust/native-messages={sum(len(t['messages']) for t in a['transactions'])}/{sum(len(t['messages']) for t in n['transactions'])}")
    if not same and a['load']==n['load']=='OK':
        for rt,nt in zip(a['transactions'],n['transactions']):
            if rt['messages']!=nt['messages']:print('  ',rt['label'],rt['messages'],nt['messages'])
nb=data['before.native'];na=data['after.native']
print('Native before/after stable:',all(nb[k]['load']==na[k]['load'] and [t['messages'] for t in nb[k]['transactions']]==[t['messages'] for t in na[k]['transactions']] for k in nb))
implemented=['original','request_method','request_uri','request_uri_raw','query_string']
for name in implemented:
    assert data['before.rust'][name]['load']=='ERROR'
    assert data['after.rust'][name]['load']==data['before.native'][name]['load']==data['after.native'][name]['load']=='OK'
    assert [t['messages'] for t in data['after.rust'][name]['transactions']]==[t['messages'] for t in data['after.native'][name]['transactions']]
    for client in ('rust','native'):
        txs=data[f'after.{client}'][name]['transactions']
        assert txs[0]['messages']==txs[-1]['messages'],(name,'repeat')
        for t in txs:
            if name=='original': assert t['messages']==[[200199,'method-count-one','']]
            else:
                assert len(t['messages'])==6
                assert len([m for m in t['messages'] if '-count-1-' in m[1]])==3
                assert not [m for m in t['messages'] if '-count-0-' in m[1] or '-count-2-' in m[1]]
for rev in ('before','after'):
    for client in ('rust','native'):
        for case in data[f'{rev}.{client}'].values():
            for tx in case['transactions']:
                assert all(value==('Ok(Continue)' if client=='rust' else '1') for stage,value in tx['returns'])
    assert [t['messages'] for t in data[f'{rev}.rust']['ordinary']['transactions']]==[t['messages'] for t in data[f'{rev}.native']['ordinary']['transactions']]
for name in data['after.rust']:
    assert [t['messages'] for t in data['before.native'][name]['transactions']]==[t['messages'] for t in data['after.native'][name]['transactions']]
    if name.startswith('key-') or name=='dotted-error':
        assert all(d[name]['load']=='ERROR' for d in data.values())
for rev in ('before','after'):
    assert data[f'{rev}.rust']['protocol-control']['load']=='ERROR'
    assert data[f'{rev}.native']['protocol-control']['load']=='OK'
    assert all(t['messages']==[[240001,'protocol-count-one',('HTTP/1.0' if t['index']==1 else 'HTTP/1.1')]] for t in data[f'{rev}.native']['protocol-control']['transactions'])
print('Known-answer assertions: PASS. Protocol is a separate remaining capability gap, not a passed pairing.')
