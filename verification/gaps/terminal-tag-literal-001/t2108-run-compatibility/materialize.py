import json,pathlib,hashlib
p=pathlib.Path(__file__).resolve().parent
cases=json.loads((p/'original-inputs.json').read_text())
pre='SecRuleEngine On\nSecRule REQUEST_METHOD "@streq OPTIONS" "id:210801,phase:1,pass,log,msg:\'pear\',tag:\'kiwi\'"\n'
base='SecRule REQUEST_METHOD "@streq OPTIONS" "id:210802,phase:1,pass,log,msg:\'plum\',logdata:\'lime\',tag:\'apple\',tag:\'apple\',tag:\'mango'
following='SecRule REQUEST_METHOD "@streq OPTIONS" "id:210803,phase:1,pass,log,msg:\'apricot\',tag:\'peach\'"\n'
tails={'4lf':'\n'*4,'7cr':'\r'*7,'5crlf':'\r\n'*5,'mixed5':'\n\r\r\n\r','mixed9':'\r\n\n\r\r\n\r\n\n','mixed17':('\n\r\r\n'*4)+'\r'}
for name,tail in tails.items():
 for closed in (False,True):
  for middle in (False,True):
   key=f'new-{name}-'+('closed' if closed else 'open')+('-middle' if middle else '-eof')
   cases[key]=pre+base+("'" if closed else '')+'"\t  \t'+tail+(following if middle else '')
# Nonterminal CR/LF run followed by significant ordinary whitespace/text is not pure EOF ending.
for name,post in {'space':' ','tab':'\t','fruit':'pear'}.items():
 cases['new-mixed5-post-'+name]=pre+base+'"\t\n\r\r\n\r'+post
for n,s in cases.items():(p/'fixtures'/f'{n}.conf').write_bytes(s.encode('ascii'))
(p/'all-inputs.json').write_text(json.dumps(cases,indent=2)+'\n')
(p/'manifest').write_text(''.join(f'{p}/fixtures/{n}.conf\n' for n in cases))
(p/'fixture-sha256.txt').write_text(''.join(hashlib.sha256(s.encode('ascii')).hexdigest()+f'  fixtures/{n}.conf\n' for n,s in cases.items()))
print(len(cases))
