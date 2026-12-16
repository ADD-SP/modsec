from pathlib import Path
p=Path(__file__).parent
cases=[('absent','none',[]),('attached-empty','late',[]),('unrelated','late',[('X-Fruit','pear')]),('empty','late',[('Content-Type','')]),('plain','late',[('Content-Type','text/plain')]),('pear','late',[('Content-Type','text/pear')]),('parameter','late',[('Content-Type','text/plain; charset=utf-8')]),('pear-parameter','late',[('Content-Type','text/pear; fruit=plum')]),('spaces','late',[('Content-Type',' text/pear ; fruit=plum')]),('tab','late',[('Content-Type','\ttext/pear\t; fruit=plum')]),('leading-semicolon','late',[('Content-Type','; fruit=plum')]),('duplicate','late',[('Content-Type','text/pear'),('content-type','text/plum; fruit=apple')]),('duplicate-empty','late',[('Content-Type','text/pear'),('CONTENT-TYPE','')]),('early-pear','early',[('Content-Type','text/pear; fruit=plum')])]
# TSV encodes header names/values as hex; '-' means empty collection.
(p/'inputs.tsv').write_text(''.join(n+'\t'+timing+'\t'+(','.join(k.encode().hex()+':'+v.encode().hex() for k,v in hs) or '-')+'\n' for n,timing,hs in cases))
r=['SecRuleEngine On','SecResponseBodyAccess On','SecResponseBodyMimeType text/plain text/pear text/plum']
for phase in range(1,6):
 r.append(f'''SecAction "id:{965000+phase*10},phase:{phase},pass,log,msg:'fruit-p{phase}',logdata:'ct=<%{{RESPONSE_CONTENT_TYPE}}>'"''')
 r.append(f'''SecRule RESPONSE_CONTENT_TYPE "@rx ^$" "id:{965001+phase*10},phase:{phase},pass,log,msg:'fruit-empty-p{phase}'"''')
 r.append(f'''SecRule RESPONSE_CONTENT_TYPE "@streq text/pear" "id:{965002+phase*10},phase:{phase},pass,log,msg:'fruit-pear-p{phase}'"''')
 r.append(f'''SecRule &RESPONSE_CONTENT_TYPE "@eq 1" "id:{965003+phase*10},phase:{phase},pass,log,msg:'fruit-count-one-p{phase}'"''')
(p/'count-target.conf').write_text('\n'.join(r)+'\n')
(p/'shared.conf').write_text('\n'.join(x for x in r if '&RESPONSE_CONTENT_TYPE' not in x)+'\n')
