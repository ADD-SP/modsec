from pathlib import Path
import json
p=Path(__file__).parent
cases={};cur=None;stage=None
for line in (p/'native.stdout').read_text().splitlines():
    if line.startswith('case='):
        cur=cases[line[5:]]={'snapshots':{},'returns':[]}
    elif line.startswith('snapshot='):
        fields=dict(x.split('=',1) for x in line.split())
        stage=cur['snapshots'][fields['snapshot']]={'scalar':bytes.fromhex(fields['scalar']).decode(),'scalar_present':fields['scalar_present']=='1','tx':{},'messages':[]}
    elif line.startswith('tx='):
        fields=dict(x.split('=',1) for x in line.split())
        stage['tx'][fields['tx']]={'present':fields['present']=='1','value':bytes.fromhex(fields['value']).decode()}
    elif line.startswith('message='):
        fields=dict(x.split('=',1) for x in line.split())
        stage['messages'].append({'id':int(fields['message']),'msg':bytes.fromhex(fields['msg']).decode(),'data':bytes.fromhex(fields['data']).decode()})
    elif cur is not None and line.split('=',1)[0] in ('connection','uri','add','p1','p2','p3','p5'):
        cur['returns'].append(line)
assert len(cases)==49
for name,c in cases.items():
    assert all(x.endswith('=1') for x in c['returns']),name
    snapshots=c['snapshots'];old=[]
    for phase in (1,2,3,5):
        snap=snapshots[f'after{phase}']
        assert snap['messages'][:len(old)]==old, (name,'retained changed')
        old=snap['messages']
        scalar=snap['scalar']
        own=[m for m in snap['messages'] if m['id']==972700+phase*20]
        assert len(own)==1 and own[0]['data']==f'scalar=[{scalar}]',name
        assert snap['tx'][f'p{phase}']['value']==scalar, name
        base=972700+phase*20
        tokens=['text/pear','text/plum','text/saffron','text/indigo','Text/Pear','']
        expected=[base,base+1]+([base+2+tokens.index(scalar)] if scalar in tokens else [])+([base+9] if scalar=='text/pear' else [])
        actual=[m['id'] for m in snap['messages'] if base<=m['id']<base+20]
        assert actual==expected,(name,phase,actual,expected)
        assert not any(m['msg'].startswith('fruit-miss') for m in snap['messages']),name
    for phase in (1,2,3):
        assert snapshots['after5']['tx'][f'p{phase}']==snapshots[f'after{phase}']['tx'][f'p{phase}'],name
(p/'normalized.json').write_text(json.dumps(cases,indent=2)+'\n')
with (p/'summary.tsv').open('w') as out:
    out.write('case\tp1_scalar\tp2_scalar\tp3_scalar\tp5_scalar\tp1_tx_at_p5\tp2_tx_at_p5\tp3_tx_at_p5\tfinal_message_ids\n')
    for name,c in cases.items():
        s=c['snapshots'];final=s['after5']
        out.write('\t'.join([name]+[json.dumps(s[f'after{n}']['scalar']) for n in (1,2,3,5)]+[json.dumps(final['tx'][f'p{n}']['value']) for n in (1,2,3)]+[','.join(str(m['id']) for m in final['messages'])])+'\n')
print('49 cases; all returns 1; retained messages stable; exact scalar logdata and TX stage copies verified; no mango miss message')
