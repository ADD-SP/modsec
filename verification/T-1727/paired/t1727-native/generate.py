from pathlib import Path
p=Path(__file__).parent
rules=['SecRuleEngine On']
for phase in (1,2,3,5):
    base=972700+phase*20
    rules += [f'''SecAction "id:{base},phase:{phase},pass,log,msg:'fruit-p{phase}',logdata:'scalar=[%{{RESPONSE_CONTENT_TYPE}}]',setvar:'tx.p{phase}=%{{RESPONSE_CONTENT_TYPE}}'"''',f'''SecAction "id:{base+1},phase:{phase},pass,log,msg:'fruit-copy-p{phase}',logdata:'copy=[%{{TX.p{phase}}}]|p1=[%{{TX.p1}}]|p2=[%{{TX.p2}}]|p3=[%{{TX.p3}}]'"''']
    for i, token in enumerate(('text/pear','text/plum','text/saffron','text/indigo','Text/Pear','')):
        rules += [f'''SecRule RESPONSE_CONTENT_TYPE "@streq {token}" "id:{base+2+i},phase:{phase},pass,log,msg:'fruit-match-{i}-p{phase}',logdata:'scalar=[%{{RESPONSE_CONTENT_TYPE}}]|matched=[%{{MATCHED_VAR}}]'"''']
    rules += [f'''SecRule RESPONSE_CONTENT_TYPE "@streq text/mango" "id:{base+8},phase:{phase},pass,log,msg:'fruit-miss-p{phase}',logdata:'scalar=[%{{RESPONSE_CONTENT_TYPE}}]'"''', f'''SecRule TX:p{phase} "@streq text/pear" "id:{base+9},phase:{phase},pass,log,msg:'fruit-tx-pear-p{phase}',logdata:'copy=[%{{MATCHED_VAR}}]'"''']
rules=[r.replace('@streq \"', '@rx ^$\"') for r in rules]
(p/'shared.conf').write_text('\n'.join(rules)+'\n')
cases=[('pear',[('Content-Type','text/pear')]),('plum',[('Content-Type','text/plum')]),('saffron',[('Content-Type','text/saffron; dye=gold')]),('indigo',[('Content-Type','text/indigo; dye=blue')]),('empty',[('Content-Type','')]),('unrelated',[('X-Fruit','pear')]),('attached-empty',[]),('parameter',[('Content-Type','text/pear; fruit=plum')]),('key-case',[('cOnTeNt-TyPe','text/pear')]),('value-case',[('Content-Type','Text/Pear')]),('spaces',[('Content-Type',' text/pear ; fruit=plum')]),('leading-semicolon',[('Content-Type','; fruit=plum')]),('duplicate-last',[('Content-Type','text/pear'),('content-type','text/plum; fruit=pear')]),('duplicate-empty',[('Content-Type','text/pear'),('CONTENT-TYPE','')])]
rows=[]
for timing in ('before1','between1_2','after2'):
    for name,headers in cases:
        hs=','.join(k.encode().hex()+':'+v.encode().hex() for k,v in headers) or '-'
        rows.append(f'{timing}-{name}\t{timing}\t{hs}')
    rows.append(f'{timing}-fresh-absent\tnone\t-')
    rows.append(f'{timing}-fresh-pear\t{timing}\t436f6e74656e742d54797065:746578742f70656172')
rows.append('no-attachment\tnone\t-')
(p/'inputs.tsv').write_text('\n'.join(rows)+'\n')
