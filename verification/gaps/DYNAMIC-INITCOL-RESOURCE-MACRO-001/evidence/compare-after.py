import json
from pathlib import Path
p=Path(__file__).parent
def parse(name):
    cases={}; case=tx=None
    for line in (p/name).read_text().splitlines():
        f=line.split('\t')
        if f[0]=='CASE':case=cases.setdefault(f[1],{'transactions':{}})
        elif f[0]=='LOAD':case['load']=f[1:]
        elif f[0]=='TX':tx=case['transactions'].setdefault(f[1],{'returns':{},'messages':[],'header_returns':[]})
        elif f[0]=='RETURN':tx['returns'][f[1]]=f[2]
        elif f[0]=='HEADER_RETURN':tx['header_returns'].append(f[1])
        elif f[0]=='KEY':tx['rust_only_key']=f[1]
        elif f[0]=='MSG':tx['messages'].append({'id':int(f[1]),'message':f[2],'logdata':f[3]})
    return cases
n=parse('native.raw.tsv'); r=parse('rust-after.raw.tsv')
(p/'rust-after.normalized.json').write_text(json.dumps(r,indent=2)+'\n')
old=parse('native-before.raw.tsv')
assert n == old, 'Native ordered observations changed since BEFORE'
assert set(n)==set(r) and len(r)==5
summary=[]
differences=[]
for c in n:
    assert n[c]['load'][0]==r[c]['load'][0]=='OK'
    assert set(n[c]['transactions'])==set(r[c]['transactions'])
    equal=success=0
    for t,nt in n[c]['transactions'].items():
        rt=r[c]['transactions'][t]
        msg_equal=nt['messages']==rt['messages']
        phase_equal=(nt['returns']['headers']==nt['returns']['body']=='1' and rt['returns']['headers']==rt['returns']['body']=='Ok(Continue)')
        assert rt['returns']['connection']=='Ok(Continue)' and nt['returns']['connection']=='1'
        equal+=msg_equal; success+=phase_equal
        if not(msg_equal and phase_equal):
            differences.append({'case':c,'transaction':t,'ordered_messages_equal':msg_equal,'native':nt,'rust':rt})
    summary.append({'case':c,'paired_transactions':len(n[c]['transactions']),'equal_ordered_messages':equal,'phase_success_pairs':success})
report={'author_evidence_not_independent':True,'source_after':'39424dedb67fb011ae4f9d98b879d0726a6c34c6','summary':summary,'native_before_after_equal':True,'before_known_answer_assertions':'passed','after_compatibility_assertion':'FAILED' if differences else 'passed','differences':differences,'compatibility_projection':'ordered rule ID/message/logdata plus success class of connection/header/body returns; Rust-only key and native URI/header returns non-comparable','same_physical_inputs_for_consumers':True,'cross_turn_physical_inode_continuity':False,'cross_turn_input_bytes_verified':True}
(p/'comparison-after.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps({'summary':summary,'differences':[(d['case'],d['transaction']) for d in differences]}))
