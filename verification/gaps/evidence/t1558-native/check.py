from pathlib import Path
import csv
p=Path(__file__).parent
rows=list(csv.DictReader((p/'rules.tsv').open(),delimiter='\t'))
cases=list(csv.DictReader((p/'transactions.tsv').open(),delimiter='\t'))
expected=['mode\tcase\tmatched_ids']
for mode,file in [('get','args-get.conf'),('post','args-post.conf'),('response','response.conf')]:
    actual={}; case=None
    for line in (p/f'native-{mode}.txt').read_text().splitlines():
        parts=line.split('\t')
        if parts[0]=='CASE': case=parts[1]; actual[case]=[]
        if parts[0]=='MATCH':
            assert parts[2:]==['pear','plum']
            actual[case].append(int(parts[1]))
        if parts[0] in ['CONNECT','URI','PHASE1','PHASE2','PHASE3','APPEND','ADDRESPONSE']: assert parts[1]=='1', parts
    for case in cases:
        source = case['get_uri'].partition('?')[2] if mode=='get' else case['post_body'] if mode=='post' else case['response_fields']
        fields=[s.split('=',1) for s in source.split('&')] if source else []
        ids=[]
        for row in rows:
            if row['file']!=file: continue
            sel=row['selector'][1:]; fam,sep,key=sel.partition(':')
            active = (mode=='get' and fam in ['ARGS','ARGS_NAMES','ARGS_GET','ARGS_GET_NAMES']) or (mode=='post' and fam in ['ARGS','ARGS_NAMES','ARGS_POST','ARGS_POST_NAMES']) or (mode=='response' and fam.startswith('RESPONSE_HEADERS'))
            count = sum(1 for k,v in fields if not sep or k==key) if active else 0
            value=str(count); op,arg=row['operator'].split(' ',1); negate=op.startswith('!')
            if negate: op=op[1:]
            yes = value==arg if op=='@streq' else arg in value
            if negate: yes=not yes
            if yes: ids.append(int(row['id']))
        assert actual[case['case']]==ids, (mode,case['case'],set(actual[case['case']])^set(ids))
        expected.append(mode+'\t'+case['case']+'\t'+','.join(map(str,ids)))
    print(mode, '8 transactions: exact ordered hit/miss IDs and message/data validated')
(p/'native-expected.tsv').write_text('\n'.join(expected)+'\n')

# Check public raw collection readback and untouched default server logs.
associations=['mode\tcase\tnative_unique_id']
families=['ARGS','ARGS_GET','ARGS_POST','ARGS_NAMES','ARGS_GET_NAMES','ARGS_POST_NAMES','RESPONSE_HEADERS','RESPONSE_HEADERS_NAMES']
for mode in ['get','post','response']:
    actual={}; current=None
    for line in (p/f'native-{mode}.txt').read_text().splitlines():
        v=line.split('\t')
        if v[0]=='CASE': current=v[1]; actual[current]={'ids':[],'read':{}}
        if v[0]=='MATCH': actual[current]['ids'].append(int(v[1]))
        if v[0]=='READ':
            assert int(v[2])==len(v[3:])
            actual[current]['read'][v[1]]=v[3:]
    raw=(p/f'native-{mode}.stderr').read_text().splitlines()
    pos=0; seen=set()
    for case in cases:
        a=actual[case['case']]
        source=case['get_uri'].partition('?')[2] if mode=='get' else case['post_body'] if mode=='post' else case['response_fields']
        fields=[s.split('=',1) for s in source.split('&')] if source else []
        for fam in families:
            active=(mode=='get' and fam in ['ARGS','ARGS_GET','ARGS_NAMES','ARGS_GET_NAMES']) or (mode=='post' and fam in ['ARGS','ARGS_POST','ARGS_NAMES','ARGS_POST_NAMES']) or (mode=='response' and fam.startswith('RESPONSE_HEADERS'))
            want=sorted(k+'='+(k if fam.endswith('_NAMES') else v) for k,v in fields) if active else []
            assert a['read'][fam]==want,(mode,case['case'],fam,a['read'][fam],want)
        logids=[]; unique=set()
        for line in raw[pos:pos+len(a['ids'])]:
            logids.append(int(line.split('[id "')[1].split('"')[0]))
            unique.add(line.split('[unique_id "')[1].split('"')[0])
            assert '[msg "pear"]' in line and '[data "plum"]' in line
        assert logids==a['ids']
        assert len(unique)==1 and not (unique & seen)
        seen.update(unique)
        associations.append(mode+'\t'+case['case']+'\t'+next(iter(unique)))
        pos+=len(a['ids'])
    assert pos==len(raw)
    print(mode,'raw readback and server log IDs/unique transaction associations validated')
(p/'native-associations.tsv').write_text('\n'.join(associations)+'\n')
