import json
import compare as before
p=before.p
n=before.parse('native.raw.tsv'); r=before.parse('rust-integration.raw.tsv')
(p/'rust-integration.normalized.json').write_text(json.dumps(r,indent=2)+'\n')
old=before.parse('native-before.raw.tsv')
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
report={'author_evidence_not_independent':True,'source_after':'c34f440365d0985e972fa221b14ee3a8c531d610','summary':summary,'native_before_after_equal':True,'before_known_answer_assertions':'passed','after_compatibility_assertion':'FAILED' if differences else 'passed','differences':differences,'compatibility_projection':'ordered rule ID/message/logdata plus success class of connection/header/body returns; Rust-only key and native URI/header returns non-comparable','same_physical_inputs_for_consumers':True,'cross_turn_physical_inode_continuity':False,'cross_turn_input_bytes_verified':True}
(p/'comparison-integration.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps({'summary':summary,'differences':[(d['case'],d['transaction']) for d in differences]}))
assert not differences, 'AFTER paired observable compatibility failed; see comparison-integration.json'
