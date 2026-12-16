from pathlib import Path
import json,re
base=Path(__file__).resolve().parent
index=json.loads((base/'index.json').read_text())
summary=[]
for spec in index:
    text=(base/'raw'/f"{spec['file']}.stdout").read_text()
    assert text.splitlines()[0]=='CONFIG '+(base/'fixtures'/spec['file']).read_bytes().hex()
    load=next(x for x in text.splitlines() if x.startswith('LOAD '))
    if int(load.split()[1])<0:
        summary.append(dict(**spec,load=load,transactions=[]))
        continue
    txs=[]
    for block in text.split('BEGIN ')[1:]:
        lines=block.splitlines()
        tx={'order':int(lines[0].split()[0]),'method':lines[0].split()[1],'returns':{},'host':[],'snapshots':{}}
        stage=None
        for line in lines[1:]:
            if line.startswith('HOST '):
                msg=bytes.fromhex(line[5:]).decode()
                tx['host'].append(dict(id=int(re.search(r'\[id "(\d+)"\]',msg)[1]),raw=msg))
            elif line.startswith('RETURN '):
                _,name,value=line.split();tx['returns'][name]=int(value)
            elif line.startswith('SNAP '):
                stage=line[5:];tx['snapshots'][stage]={'events':[],'tx':{}}
            elif line.startswith('EVENT '):
                _,id,phase,values=line.split(' ',3)
                msg,data=values.split('|')
                tx['snapshots'][stage]['events'].append(dict(id=int(id),phase=int(phase),msg=bytes.fromhex(msg).decode(),data=bytes.fromhex(data).decode()))
            elif line.startswith('TX '):
                _,key,presence,value=line.split(' ',3)
                tx['snapshots'][stage]['tx'][key]=None if presence=='missing' else bytes.fromhex(value).decode()
        snapshots=tx['snapshots']
        assert snapshots['request_headers']==snapshots['logging']
        assert [h['id'] for h in tx['host']]==[e['id'] for e in snapshots['logging']['events']]
        assert all(v==1 for v in tx['returns'].values())
        txs.append(tx)
    assert len(txs)==8
    assert txs[0]['snapshots']==txs[2]['snapshots']
    first=txs[0]['snapshots']['logging']
    assert 917219 in [e['id'] for e in first['events']] if spec['state']!='direct_projection' else True
    if spec['kind']=='rule':
        for t in txs:
            if t['method']!='PUT': assert t['snapshots']['logging']['tx']['saved'] is None
    else:
        assert first['tx']['saved']==''
    summary.append(dict(**spec,transactions=txs))
(base/'normalized.json').write_text(json.dumps(summary,indent=2)+'\n')
with (base/'summary.tsv').open('w') as f:
    f.write('file\tPUT_saved_JSON\tPUT_source_data_JSON\tPUT_ordered_IDs\tGET_saved_JSON\n')
    for s in summary:
        if not s['transactions']:
            f.write(s['file']+'\tLOAD_REJECTED\n');continue
        first=s['transactions'][0]['snapshots']['logging']
        second=s['transactions'][1]['snapshots']['logging']
        data=[e['data'] for e in first['events'] if e['id']==917211]
        f.write('\t'.join([s['file'],json.dumps(first['tx']['saved']),json.dumps(data),','.join(str(e['id']) for e in first['events']),json.dumps(second['tx']['saved'])])+'\n')
print('normalized',len(summary),'transactions',sum(len(s['transactions']) for s in summary),'all source/fresh/count/host-order checks passed')
