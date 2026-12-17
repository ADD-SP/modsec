import json,pathlib,hashlib
p=pathlib.Path('/tmp/t2089-before');(p/'fixtures').mkdir(exist_ok=True)
cases=json.loads((p/'inputs.json').read_text())
base='SecRuleEngine On\nSecRule REQUEST_METHOD "@streq OPTIONS" "id:208901,phase:1,pass,log,msg:\'pear\',logdata:\'kiwi\',tag:\'mango'
following='SecRule REQUEST_METHOD "@streq OPTIONS" "id:208902,phase:1,pass,log,msg:\'plum\',logdata:\'lime\',tag:\'peach\'"\n'
tails={'cr':'\r','cr-cr':'\r\r','triple-lf':'\n\n\n','triple-crlf':'\r\n\r\n\r\n','lf-crlf':'\n\r\n','crlf-lf':'\r\n\n','crlf-cr':'\r\n\r'}
for n,tail in tails.items():
 for closed in (False,True):
  text=base+("'" if closed else '')+'"\t'+tail
  for nxt in (False,True):
   key='variant-'+n+('-closed' if closed else '-open')+('-next' if nxt else '-eof')
   cases[key]=text+(following if nxt else '')
for n,s in cases.items():(p/'fixtures'/f'{n}.conf').write_bytes(s.encode('ascii'))
(p/'all-inputs.json').write_text(json.dumps(cases,indent=2)+'\n')
(p/'manifest').write_text(''.join(f'{p}/fixtures/{n}.conf\n' for n in cases))
(p/'fixture-sha256.txt').write_text(''.join(hashlib.sha256(s.encode('ascii')).hexdigest()+f'  fixtures/{n}.conf\n' for n,s in cases.items()))
print(len(cases),'physical fixtures')
