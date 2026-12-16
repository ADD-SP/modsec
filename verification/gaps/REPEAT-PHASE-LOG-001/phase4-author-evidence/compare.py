import json,pathlib
root=pathlib.Path(__file__).parent

def parse(p):
    rows={}; row=None
    for line in p.read_text().splitlines():
        f=line.split('\t')
        if f[0]=='CASE':
            key=tuple(f[1:]); row={'messages':[],'snapshots':[],'returns':[],'direct_tx':{}};rows[key]=row
        elif f[0]=='MSG': row['messages'].append([int(f[1]),bytes.fromhex(f[2]).decode(),bytes.fromhex(f[3]).decode()])
        elif f[0]=='SNAP':row['snapshots'].append([f[1],int(f[2])])
        elif f[0]=='RET':row['returns'].append([f[1],f[2]])
        elif f[0]=='BODY':row['body']=bytes.fromhex(f[1]).decode()
        elif f[0]=='TX':row['direct_tx'][f[1]]=None if f[2]=='absent' else bytes.fromhex(f[2]).decode()
        else:raise ValueError(line)
    return rows

def projection(row):
    return {k:row[k] for k in ['messages','snapshots','body']}

report=[]
normalized={}
for fixture in ['original','reduced']:
    runs={k:parse(root/'raw'/f'{k}-{fixture}.out') for k in ['native','head','parent']}
    normalized[fixture]={k:[dict(schedule=s,transaction=t,**r) for (s,t),r in v.items()] for k,v in runs.items()}
    for k,v in runs.items():
        assert len(v)==12
        for (s,t),r in v.items():
            assert all(x[1]==('1' if k=='native' else 'Continue') for x in r['returns'])
            assert r['body']==('apple' if t=='miss' else 'pear')
            assert sum(m[0]==164851 for m in r['messages'])==1
            assert r['messages'][-1][0]==164851
    for key,n in runs['native'].items():
        s,t=key; h=runs['head'][key]; p=runs['parent'][key]
        if s!='ordinary_twice':assert projection(n)==projection(h),(fixture,key,n,h)
        if s=='single':assert projection(n)==projection(p)
        assert projection(p)==projection(runs['head'][('single',t)]) | {'snapshots':p['snapshots']}
        assert all(x[1]==p['snapshots'][0][1] for x in p['snapshots'])
        if s=='ordinary_twice':
            assert projection(h)==projection(p)
            # Full fixture always has a phase-4 ordinary label even for RESPONSE_BODY miss.
            if fixture=='original' or t!='miss':assert projection(n)!=projection(h)
        if s.startswith('optin') and (fixture=='original' or t!='miss'):assert projection(h)!=projection(p)
        report.append({'fixture':fixture,'schedule':s,'transaction':t,'native_messages':n['messages'],
                       'head_messages':h['messages'],'parent_messages':p['messages'],
                       'native_head_equal':projection(n)==projection(h)})
    for k,v in runs.items():
        for s in ['single','ordinary_twice','optin_twice','optin_thrice']:
            assert projection(v[(s,'hit')])==projection(v[(s,'fresh')])
(root/'normalized.json').write_text(json.dumps(normalized,indent=2)+'\n')
(root/'comparison.json').write_text(json.dumps(report,indent=2)+'\n')
print('PASS: 2 physical fixtures x 4 schedules x 3 fresh transactions x 3 clients/revisions = 72 measured rows')
print('PASS: all single calls match; all head opt-in repeat calls match native ordered retained labels, snapshots and body')
print('PASS: parent fallback and head default stay once-only; full original miss demonstrates phase-4 entry even without body hit')
print('PASS: hit/fresh match at every schedule; one and only one final phase-5 reader per transaction')
