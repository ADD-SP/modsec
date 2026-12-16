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
            yes = {'@beginsWith': lambda: value.startswith(arg), '@endsWith': lambda: value.endswith(arg), '@containsWord': lambda: arg in value, '@strmatch': lambda: arg in value, '@within': lambda: value in arg}[op]()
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
# Verify the separately retained public decimal-text observations, not just IDs.
for mode,file in [('get','args-get.conf'),('post','args-post.conf'),('response','response.conf')]:
    expected_decimal={}
    for case in cases:
        source = case['get_uri'].partition('?')[2] if mode=='get' else case['post_body'] if mode=='post' else case['response_fields']
        fields=[s.split('=',1) for s in source.split('&')] if source else []
        want=[]
        for row in rows:
            if row['file']!=file or row['operator'] not in ['@strmatch 0','@strmatch 1','@strmatch 2']: continue
            fam,sep,key=row['selector'][1:].partition(':')
            active=(mode=='get' and fam in ['ARGS','ARGS_NAMES','ARGS_GET','ARGS_GET_NAMES']) or (mode=='post' and fam in ['ARGS','ARGS_NAMES','ARGS_POST','ARGS_POST_NAMES']) or (mode=='response' and fam.startswith('RESPONSE_HEADERS'))
            value=str(sum(1 for k,v in fields if not sep or k==key) if active else 0)
            if row['operator'].split()[1] in value: want.append([row['id'],'pear',value])
        expected_decimal[case['case']]=want
    current=None; got={}
    for line in (p/f'decimal-{mode}.txt').read_text().splitlines():
        cells=line.split('\t')
        if cells[0]=='CASE': current=cells[1]; got[current]=[]
        if cells[0]=='MATCH': got[current].append(cells[1:])
    assert got==expected_decimal, mode
    print(mode, 'public MATCHED_VAR decimal logdata 0/1/2/10 validated')
# Coverage is per family/operator (not a claim of nonzero wrong-source counts).
summary=['mode\tfamily\toperator\thits\tmisses']
for mode,file in [('get','args-get.conf'),('post','args-post.conf'),('response','response.conf')]:
    groups={}
    hitsets={}
    for line in (p/'native-expected.tsv').read_text().splitlines()[1:]:
        m,c,ids=line.split('\t')
        if m==mode: hitsets[c]=set(ids.split(','))
    for row in rows:
        if row['file']!=file: continue
        fam=row['selector'][1:].partition(':')[0]; op=row['operator'].split()[0].lstrip('!')
        pair=groups.setdefault((fam,op),[0,0])
        for hitset in hitsets.values(): pair[0 if row['id'] in hitset else 1]+=1
    for (fam,op),(yes,no) in groups.items():
        assert yes>0 and no>0,(mode,fam,op,yes,no)
        summary.append(f'{mode}\t{fam}\t{op}\t{yes}\t{no}')
(p/'coverage.tsv').write_text('\n'.join(summary)+'\n')
print('all 70 mode/family/operator groups have measured hits AND misses')
mini={}; current=None
for line in (p/'minimal.txt').read_text().splitlines():
    cells=line.split('\t')
    if cells[0]=='CASE':current=cells[1];mini[current]=[]
    if cells[0]=='MATCH':mini[current].append(cells[1:])
for case in cases:
    name=case['case']
    want=([[str(n),'pear','1'] for n in range(1590001,1590006)] if name in ['single','empty-value','other-name'] else [[str(n),'pear','10'] for n in [1590001,1590003,1590004]] if name=='ten' else [])
    assert mini[name]==want,(name,mini[name],want)
print('minimal five-rule reproduction validated; containsWord 1 matches decimal 10')
