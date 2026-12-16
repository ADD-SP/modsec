#!/usr/bin/env python3
"""Compare saved native observations; never executes native code or edits fixtures."""
import collections
import json
from pathlib import Path
import shlex
import sys

KEYS = ('fruit', 'hit', 'later', 'observed', 'unexpected', 'readback')

def decode(value):
    return None if value == '-' else bytes.fromhex(value).decode('ascii')

def rust_records(path):
    records = {}
    for line in Path(path).read_text().splitlines():
        f = line.split('\t')
        if f[0] == 'CASE':
            key = (f[1], int(f[2]))
            cur = {'uri': decode(f[3]), 'stages': {}, 'results': {}, 'host': [], 'rules': []}
            records[key] = cur
        elif f[0] == 'SNAP':
            stage = {'tx': {}, 'messages': []}
            cur['stages'][f[1]] = stage
        elif f[0] == 'TXVAL':
            stage['tx'][decode(f[1])] = decode(f[2])
        elif f[0] == 'MESSAGE':
            stage['messages'].append({'id': int(f[3]), 'msg': decode(f[4]), 'data': decode(f[5]), 'phase':int(f[2]), 'occurrence':int(f[1]), 'raw_msg':decode(f[6]), 'raw_data':decode(f[7])})
        elif f[0] == 'RESULT':
            cur['results'][f[1]] = f[2]
        elif f[0] == 'HOST':
            cur['host'].append({'id': int(f[3]), 'msg':decode(f[4]), 'data':decode(f[5]), 'phase':int(f[1]), 'occurrence':int(f[2])})
        elif f[0] == 'RULE':
            cur['rules'].append({'phase':int(f[1]), 'id':int(f[2]), 'matched':f[3]=='true'})
    return records

def native_records(root):
    records = {}
    for config in sorted((Path(root)/'rules').glob('*.conf')):
        path = Path(root)/'raw'/(config.stem+'.txt')
        raw = path.read_text()
        load = next(line for line in raw.splitlines() if line.startswith('LOAD '))
        parts = shlex.split(load)
        assert int(parts[1]) >= 0 and parts[3] == ''
        for line in raw.splitlines():
            f = shlex.split(line)
            if not f:
                continue
            if f[0] == 'TX':
                cur = {'uri':f[3], 'stages':{}, 'results':{}, 'host':[]}
                records[(path.stem,int(f[1]))] = cur
            elif f[0] == 'READ':
                tx = {}
                for field in f[2:]:
                    name,value = field.split('=',1)
                    if name.startswith('TX:'):
                        tx[name[3:]] = None if value == '<absent>' else value
                cur['stages'][f[1]] = {'tx':tx,'messages':[]}
            elif f[0] in ('HOST','RETAINED_HEADERS','RETAINED_BODY'):
                data=dict(field.split('=',1) for field in f[1:])
                message={'id':int(data['id']),'msg':data['msg'],'data':data['data']}
                if f[0]=='HOST':
                    cur['host'].append(message)
                else:
                    cur['stages']['headers' if f[0]=='RETAINED_HEADERS' else 'body']['messages'].append(message)
            elif f[0] in ('CONNECTION','URI_RESULT','HEADERS_RESULT','BODY_RESULT'):
                name={'CONNECTION':'connection','URI_RESULT':'uri','HEADERS_RESULT':'headers','BODY_RESULT':'body'}[f[0]]
                cur['results'][name]=f[1]
    return records

def messages_projection(messages):
    # Native public RuleMessage stores strings, not Rust Option presence bits.
    # Only absence of msg/logdata projects to the native empty string; TX never does.
    return [{'id':m['id'],'msg':m['msg'] or '', 'data':m['data'] or ''} for m in messages]

def differences(native,rust):
    diffs=[]
    def compare(where,n,r):
        if n != r:
            diffs.append({'field':where,'native':n,'rust':r})
    compare('uri',native['uri'],rust['uri'])
    if 'uri' in native['results']:
        assert native['results']['uri'] == '1' # no Rust processURI return exists
    for phase in ('connection','headers','body'):
        compare('result.'+phase, native['results'][phase]=='1', rust['results'][phase]=='Ok(Continue)')
    for phase in ('fresh','headers','body'):
        for key in KEYS:
            compare(f'{phase}.TX:{key}',native['stages'][phase]['tx'][key],rust['stages'][phase]['tx'][key])
        compare(phase+'.ordered_messages', native['stages'][phase]['messages'], messages_projection(rust['stages'][phase]['messages']))
    compare('ordered_host_messages',native['host'],messages_projection(rust['host']))
    return diffs

def self_test():
    assert decode('-') is None and decode('') == ''
    base={'uri':'/fruit','results':dict.fromkeys(('connection','headers','body'),'1'), 'stages':{p:{'tx':dict.fromkeys(KEYS),'messages':[]} for p in ('fresh','headers','body')},'host':[]}
    r=json.loads(json.dumps(base));r['results']=dict.fromkeys(('connection','headers','body'),'Ok(Continue)')
    assert not differences(base,r)
    r['results']['headers']='Err(MissingVariable)'
    assert differences(base,r) # no-error absence is NEVER equivalent to a Rust error
    r['results']['headers']='Ok(Continue)';r['stages']['body']['tx']['hit']=''
    assert differences(base,r) # absent and empty TX values differ
    r['stages']['body']['tx']['hit']=None
    a={'id':100,'msg':'apple','data':''};b={'id':190,'msg':'plum','data':'plum-data'}
    base['stages']['headers']['messages']=[a,b];r['stages']['headers']['messages']=[b,a]
    assert differences(base,r) # ordering matters
    r['stages']['headers']['messages']=[a,b]
    assert not differences(base,r)
    r['stages']['headers']['messages'][0]=dict(a,msg='pear')
    assert differences(base,r)

if __name__ == '__main__':
    self_test()
    native=native_records(sys.argv[1]);rust=rust_records(sys.argv[2]);assert len(native)==len(rust)==144 and native.keys()==rust.keys()
    out=Path(sys.argv[3]);out.mkdir(exist_ok=True)
    rows=[]
    for key in native:
        rows.append({'config':key[0],'transaction':key[1],'native':native[key],'rust':rust[key], 'differences':differences(native[key],rust[key])})
    (out/'normalized.json').write_text(json.dumps(rows,indent=2)+'\n')
    count=collections.Counter(row['config'] for row in rows if row['differences'])
    summary={'transactions':len(rows),'equivalent_for_compared_fields':sum(not row['differences'] for row in rows),'different_transactions':dict(count),'different_fields':sum(len(row['differences']) for row in rows),'native_unavailable':['TX keys other than '+','.join(KEYS),'rule evaluation observer trace incl nonmatches','msg/logdata Option presence','rule phase contexts (native messages do not carry phase in saved records)'],'rust_unavailable':['MATCHED_VAR and MATCHED_VAR_NAME host readback (unsupported public selectors)','processURI return (metadata attached by Request)']}
    (out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
    print(json.dumps(summary,indent=2))
    # Differences are data, not tool failure; never labelled compatibility successes.
