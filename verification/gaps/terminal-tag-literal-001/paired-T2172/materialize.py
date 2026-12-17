import pathlib,json
p=pathlib.Path('/tmp/t2172-pairs')
cases={'original-fresh-closed-cr-next':'SecRuleEngine On\nSecRule REQUEST_METHOD "@streq OPTIONS" "id:213001,phase:1,pass,log,msg:\'citrus\',tag:\'fig\'"\nSecRule REQUEST_METHOD "@streq OPTIONS" "id:213002,phase:1,pass,log,msg:\'date\',logdata:\'raisin\',tag:\'grape\',tag:\'grape\',tag:\'nectarine\'"\rSecRule REQUEST_METHOD "@streq OPTIONS" "id:213003,phase:1,pass,log,msg:\'melon\',tag:\'currant\'"\n'}
spec=[]
for padding,padname in [('', 'none'),(' ', 'space'),('\t','tab'),(' \t','space-tab')]:
 for ending,endname in [('\r','cr'),('\r'*5,'5cr'),('\r\r\n','2crlf'),('\r\n\n\r\r\n','mixed')]:
  spec.append((f'new-{padname}-{endname}-next',padding,ending,'next','closed'))
for ending,name in [('', 'bare'),('\r','cr'),('\r'*5,'5cr'),('\n\r\n\r\r\n','mixed')]:
 spec.append((f'new-eof-{name}',' \t',ending,'eof','closed'))
spec += [
 ('new-lf-neighbor','','\n','next','closed'),
 ('new-crlf-neighbor','','\r\n','next','closed'),
 ('new-open-significant-text','',' \tguava','eof','open'),
 ('new-open-significant-comment','','\n# mango\r\n','eof','open'),
 ('new-open-following-rule','','\r\r\n','next','open'),
 ('new-closed-malformed-following','','\r','malformed','closed'),
 ('new-open-eof-run','','\n\r\r\n','eof','open'),
]
for i,(name,pad,end,following,kind) in enumerate(spec):
 a=315501+i*10; b=a+1;c=a+2
 pre=f'SecRuleEngine On\nSecRule REQUEST_METHOD "@streq HEAD" "id:{a},phase:1,pass,log,msg:\'kumquat{i}\',tag:\'persimmon{i}\'"\r\n'
 middle=f'SecRule REQUEST_URI "@streq /quince" "id:{b},phase:1,pass,log,msg:\'pomelo{i}\',logdata:\'tamarind{i}\',tag:\'lychee{i}\',tag:\'lychee{i}\',tag:\'rambutan{i}'
 middle += ("'" if kind=='closed' else '')+'"'+pad+end
 nxt=f'SecRule REQUEST_METHOD "@streq HEAD" "id:{c},phase:1,pass,log,msg:\'mulberry{i}\',tag:\'gooseberry{i}\'"\n'
 cases[name]=pre+middle+(nxt if following=='next' else 'SecRule fruit\n' if following=='malformed' else '')
for name,s in cases.items():(p/'fixtures'/f'{name}.conf').write_bytes(s.encode('ascii'))
(p/'inputs.json').write_text(json.dumps(cases,indent=2)+'\n')
(p/'manifest').write_text(''.join(str(p/'fixtures'/f'{k}.conf')+'\n' for k in cases))
print('physical configurations',len(cases))
