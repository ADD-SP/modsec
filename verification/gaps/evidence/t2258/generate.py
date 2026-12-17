from pathlib import Path
import re,hashlib
root=Path(__file__).parent
body=(root/'public-comment.md').read_text()
fence=re.search(r'```apache\n(.*?)```',body,re.S).group(1)
(root/'rules/public.conf').write_text(fence)
assert (root/'rules/public.conf').read_bytes()==fence.encode()
(root/'public-verification.txt').write_text('PR1081 comment7800493232 fenced apache bytes SHA256 '+hashlib.sha256(fence.encode()).hexdigest()+'\nExact extracted fenced example; historical fixture bytes not available or claimed. Public fresh method/URI preserved in first TSV line; all extra host settings chosen here.\n')
(root/'public.tsv').write_text('Salak\t/fruit?basket=Medlar\nGET\t/fruit?basket=Kiwi\nSalak\t/fruit?basket=Medlar\n')
(root/'rules/public-capture.conf').write_text(fence.replace('t:none,','t:none,capture,').replace("mv=%{MATCHED_VAR}'","mv=%{MATCHED_VAR};cap=%{tx.1}'"))
(root/'inputs.tsv').write_text('\n'.join([
'Plum\t/orchard?basket=Pear','GET\t/orchard?basket=Kiwi','Plum\t/orchard?basket=Pear',
'Pear\t/orchard?basket=Plum','Plum\t/orchard?basket=Pear&basket=Plum',
'Pear\t/orchard?basket=Plum&basket=Pear',
'Plum\t/orchard?basket=Pear&basket=Kiwi&basket=Plum',
'Plum\t/orchard?basket=Pear&basket=Pear',
'GET\t/orchard?basket=Pear','Plum\t/orchard?other=Pear',
'GET\t/orchard?other=Pear','GET\t/orchard?basket=',
'Plum\t/orchard?basket=&basket=Pear','GET\t/orchard',
'PEAR\t/orchard?basket=pear','Plum\t/orchard?basket=Plum&basket=Pear'
])+'\n')
for order in ['qm','mq']:
 for cap in [False,True]:
  for phase in [1,2,3]:
   name=f'{order}-c{int(cap)}-p{phase}'
   target='ARGS_GET:basket|REQUEST_METHOD' if order=='qm' else 'REQUEST_METHOD|ARGS_GET:basket'
   text='SecRuleEngine On\nSecAuditEngine Off\n'
   text+='SecAction "id:225800,phase:1,pass,nolog,setvar:tx.n=0,setvar:tx.path=seed"\n'
   text+=f'SecRule {target} "@rx ^(Pear|Plum)$" "id:225801,phase:{phase},pass,log,t:none,'+('capture,' if cap else '')+"setvar:tx.n=+1,setvar:tx.path=%{tx.path}/%{MATCHED_VAR},msg:'fruit:%{MATCHED_VAR_NAME}:%{MATCHED_VAR}',logdata:'n=%{tx.n};path=%{tx.path};name=%{MATCHED_VAR_NAME};mv=%{MATCHED_VAR};cap=%{tx.1}'"+'"\n'
   for p in range(phase,6):
    text+=f'SecAction "id:{225810+p},phase:{p},pass,log,msg:witness{p},logdata:'+"'n=%{tx.n};path=%{tx.path};cap=%{tx.1}'"+'"\n'
   text+='SecRule REQUEST_METHOD "@streq Plum" "id:225830,phase:1,pass,log,msg:method-Plum"\n'
   text+='SecRule REQUEST_URI "@streq /orchard?basket=Pear" "id:225831,phase:1,pass,log,msg:uri-Pear"\n'
   text+='SecRule RESPONSE_STATUS "@streq 200" "id:225832,phase:3,pass,log,msg:response-200"\n'
   (root/f'rules/{name}.conf').write_text(text)
   if phase==1:
    (root/f'rules/{name}-multi.conf').write_text(text.replace('pass,log,t:none,','pass,log,multiMatch,t:none,'))
    extra=text.replace('SecRule REQUEST_METHOD "@streq Plum"', 'SecRule REQUEST_METHOD "@streq Plum"')
    extra+='SecRuleUpdateTargetById 225801 ARGS_GET:other\n'
    (root/f'rules/{name}-second.conf').write_text(extra)
for c in [0,1]:
 text=(root/f'rules/qm-c{c}-p1-second.conf').read_text().replace('ARGS_GET:basket|REQUEST_METHOD','ARGS_GET:basket')
 (root/f'rules/query-c{c}-second.conf').write_text(text)
