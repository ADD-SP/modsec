import json,pathlib,hashlib
p=pathlib.Path('/tmp/t2136-pair');cases=json.loads((p/'fresh-inputs.json').read_text())
s=cases['fresh-closed-cr-next'];head,nxt=s.split('\r',1)
for name,end in {'lf':'\n','crlf':'\r\n','crcr':'\r\r','lfcr':'\n\r','crlfcr':'\r\n\r','mixed':'\r\r\n\n\r\n\r','7cr':'\r'*7}.items():
 cases['closed-'+name+'-next']=head+end+nxt
 cases['closed-'+name+'-eof']=head+end
for pad in [' ','\t',' \t']:
 tag={' ':'space','\t':'tab',' \t':'space-tab'}[pad]
 for endname,end in {'cr':'\r','crcr':'\r\r','crlf':'\r\n','mixed':'\n\r\r\n'}.items():
  cases['closed-'+tag+'-'+endname+'-next']=head+pad+end+nxt
  cases['closed-'+tag+'-'+endname+'-eof']=head+pad+end
(p/'fixtures').mkdir(exist_ok=True)
for k,s in cases.items():(p/'fixtures'/f'{k}.conf').write_bytes(s.encode('ascii'))
(p/'inputs.json').write_text(json.dumps(cases,indent=2)+'\n')
(p/'manifest').write_text(''.join(str(p/'fixtures'/f'{k}.conf')+'\n' for k in cases))
(p/'physical.json').write_text(json.dumps({k:{'sha256':hashlib.sha256(s.encode()).hexdigest(),'bytes':len(s),'hex':s.encode().hex(),'physical_lines':recs} for k,s in cases.items() for recs in [[{'line':i+1,'hex':line.hex()} for i,line in enumerate(__import__('re').split(b'\r\n|\r|\n',s.encode()))]]},indent=2)+'\n')
