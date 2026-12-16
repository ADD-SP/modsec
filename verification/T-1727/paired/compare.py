from pathlib import Path
import json
p=Path(__file__).resolve().parent

def parse(path):
    cases={}; cur=snap=None
    for line in path.read_text().splitlines():
        if line.startswith('case='): cur=cases[line[5:]]={'snapshots':{},'returns':[]}
        elif line.startswith('snapshot='):
            f=dict(x.split('=',1) for x in line.split()); snap=cur['snapshots'][f['snapshot']]={'scalar':bytes.fromhex(f['scalar']).decode(),'present':f['scalar_present']=='1','tx':{},'messages':[],'message_bytes':[],'headers':[]}
        elif line.startswith('tx='):
            f=dict(x.split('=',1) for x in line.split()); snap['tx'][f['tx']]={'present':f['present']=='1','value':bytes.fromhex(f['value']).decode()}
        elif line.startswith(('message=','message_bytes=')):
            f=dict(x.split('=',1) for x in line.split()); k='message' if 'message' in f else 'message_bytes'
            snap['messages' if k=='message' else k].append({'id':int(f[k]),'msg':bytes.fromhex(f['msg']).decode(),'data':bytes.fromhex(f['data']).decode()})
        elif line.startswith('host_headers_count='): snap['headers_count']=line.split('=',1)[1]
        elif line.startswith('host_header='):
            f=dict(x.split('=',1) for x in line.split());snap['headers'].append({'name':bytes.fromhex(f['host_header']).decode(),'value':bytes.fromhex(f['value']).decode()})
        elif cur is not None and line.split('=',1)[0] in ('connection','uri','add','p1','p2','p3','p5','attachment','response_status','response_protocol'): cur['returns'].append(line)
    return cases
native=parse(p/'t1727-native/native.stdout')
runs={s:parse(p/f'{s}.stdout') for s in ['before','after']}
assert len(native)==49
results={}
for side,cases in runs.items():
    assert list(cases)==list(native)
    differences=[];host_diffs=[];retention_errors=[]
    for name,c in cases.items():
        assert all(v.endswith('Ok(Continue)') if v.startswith(('p1=','p2=','p3=','p5=')) else v.endswith('Ok(())') for v in c['returns']),(name,c['returns'])
        assert len([v for v in c['returns'] if v.startswith(('p1=','p2=','p3=','p5='))])==4
        old=[]
        for stage,s in c['snapshots'].items():
            n=native[name]['snapshots'][stage]
            assert s['messages']==s['message_bytes'],(side,name,stage,'byte projection')
            if s['messages'][:len(old)]!=old: retention_errors.append([name,stage])
            old=s['messages']
            for field in ['messages','tx']:
                if s[field]!=n[field]: differences.append({'case':name,'stage':stage,'field':field,'native':n[field],'rust':s[field]})
            if (s['scalar'],s['present'])!=(n['scalar'],n['present']):host_diffs.append({'case':name,'stage':stage,'native':[n['scalar'],n['present']],'rust':[s['scalar'],s['present']]})
        # Host headers must remain ordered and unchanged after attachment.
        for stage,s in c['snapshots'].items():
            if 'after-attachment' in c['snapshots'] and stage!='initial':
                # Not every phase snapshot is later than attachment; compare only present headers.
                if s['headers_count']!='None': assert s['headers']==c['snapshots']['after-attachment']['headers']
    results[side]={'rule_tx_differences':differences,'host_differences_not_parity_claims':host_diffs,'retention_errors':retention_errors}
    (p/f'{side}.normalized.json').write_text(json.dumps(cases,indent=2)+'\n')
    print(side, 'cases=',len(cases),'rule_TX_differing_cases=',len(set(d['case'] for d in differences)), 'rule_TX_differences=',len(differences),'host_differences=',len(host_diffs),'retention_errors=',len(retention_errors))
    for phase in [1,2,3,5]:
        ds=[d for d in differences if d['stage']==f'after{phase}']
        print(' phase',phase,'differing_cases',len(set(d['case'] for d in ds)),'fields',len(ds))
(p/'comparison.json').write_text(json.dumps(results,indent=2)+'\n')
with (p/'summary.tsv').open('w') as out:
    out.write('case\tengine\tp1_log\tp2_log\tp3_log\tp5_log\tfinal_ids\n')
    for name in native:
        for engine,cases in [('native',native),*runs.items()]:
            c=cases[name];logs=[]
            for phase in [1,2,3,5]:
                base=972700+phase*20
                logs.append(next(m['data'] for m in c['snapshots'][f'after{phase}']['messages'] if m['id']==base))
            ids=','.join(str(m['id']) for m in c['snapshots']['after5']['messages'])
            out.write('\t'.join([name,engine,*logs,ids])+'\n')
# Known-input discriminating assertions: the actual pre-edit run is the negative
# control and the fixed run is the positive control; neither is inferred.
assert len({d['case'] for d in results['before']['rule_tx_differences']})==20
assert len(results['before']['rule_tx_differences'])==140
assert not results['after']['rule_tx_differences']
for side in ['before','after']:
    assert not results[side]['retention_errors']
    assert len(results[side]['host_differences_not_parity_claims'])==60
    assert all(d['native']==['',False] and d['rust']==['',True] for d in results[side]['host_differences_not_parity_claims'])
    for name,c in runs[side].items():
        # Later scalar and matching controls are unchanged. Copy-message logdata
        # can legitimately retain earlier wrong TX values in the BEFORE run.
        for phase in [3,5]:
            base=972700+phase*20
            own=lambda x: [m for m in x['snapshots'][f'after{phase}']['messages'] if base<=m['id']<base+20 and m['id']!=base+1]
            assert own(c)==own(native[name]),(side,name,phase,'late local control')
        if name.startswith('after2-') or name.endswith('fresh-absent') or name=='no-attachment':
            assert not any(d['case']==name for d in results[side]['rule_tx_differences'])
print('Known-input controls passed: genuine BEFORE detects 20 cases / 140 fields; AFTER 0; later scalar/match controls unchanged; all retained prefixes stable; 60 host null/present-empty distinctions explicitly excluded.')
# Physical input header ordering/counts and attachment timing are checked
# independently of the native host's null representation.
fixtures={}
for line in (p/'t1727-native/inputs.tsv').read_text().splitlines():
    name,timing,encoded=line.split('\t');headers=[]
    if encoded!='-':
        for item in encoded.split(','):
            k,v=item.split(':');headers.append({'name':bytes.fromhex(k).decode(),'value':bytes.fromhex(v).decode()})
    fixtures[name]=(timing,headers)
for side,cases in runs.items():
    for name,c in cases.items():
        timing,headers=fixtures[name]
        for stage,s in c['snapshots'].items():
            attached=(stage=='after-attachment' or stage=='after5' and timing!='none' or stage.startswith('after') and stage[-1].isdigit() and timing!='none' and int(stage[-1])>={'before1':1,'between1_2':2,'after2':3}[timing])
            assert s['headers_count']==(f'Some({len(headers)})' if attached else 'None'),(side,name,stage)
            assert s['headers']==(headers if attached else []),(side,name,stage)
            assert not any(m['id'] in (972728,972748,972768,972808) for m in s['messages'])
for name,c in native.items(): assert all(r.endswith('=1') for r in c['returns']),name
print('All physical ordered header counts/timing, mango misses, and retained native return codes checked.')
