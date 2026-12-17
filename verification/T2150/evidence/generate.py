from pathlib import Path
p=Path(__file__).parent
(p/'inputs.tsv').write_text('quince\t/fruit\nplum\t/fruit\nquince\t/fruit\nQuince\t/fruit\nlychee\t/fruit\nLychee\t/fruit\nplum\t/fruit?harvest=Quince\nquince\t/fruit?harvest=plum\nplum\t/fruit\n')
original='''SecRuleEngine On
SecRequestBodyAccess On
SecAuditEngine Off
SecAction "id:214650,phase:1,pass,nolog,setvar:tx.n=0"
SecRule REQUEST_METHOD "@rx ^(quince|QUINCE)$" "id:214651,phase:1,pass,log,multiMatch,capture,t:none,t:lowercase,t:uppercase,t:lowercase,setvar:tx.n=+1,msg:fruit,logdata:'n=%{tx.n};capture=%{tx.1}'"
SecAction "id:214652,phase:1,pass,log,msg:final,logdata:'n=%{tx.n};capture=%{tx.1}'"
'''
(p/'original.conf').write_text(original)
configs={'cycle':('REQUEST_METHOD','t:lowercase,t:uppercase,t:lowercase',True),'mixed_cycle':('ARGS_GET:harvest|REQUEST_METHOD','t:lowercase,t:uppercase,t:lowercase',True),'lower':('REQUEST_METHOD','t:lowercase',True),'repeated_lower':('REQUEST_METHOD','t:lowercase,t:lowercase',True),'identity':('REQUEST_METHOD','t:trim',True),'unchanged':('REQUEST_METHOD','t:none',True),'final_only':('REQUEST_METHOD','t:lowercase,t:uppercase,t:lowercase',False),'failed_upper':('REQUEST_METHOD','t:lowercase,t:uppercase',True),'altered_cycle':('REQUEST_METHOD','t:lowercase,t:uppercase,t:lowercase',True)}
for name,(selector,trans,multi) in configs.items():
 fruit='lychee' if name=='altered_cycle' else 'quince'; upper=fruit.upper()
 s='SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n'
 s+='SecAction "id:215010,phase:1,pass,nolog,setvar:tx.n=0,setvar:tx.path=seed,setvar:tx.rhs=start"\n'
 pat=f'^({fruit}|{upper})$' if name!='failed_upper' else f'^({fruit})$'
 actions=f"id:215011,phase:1,pass,log,{('multiMatch,' if multi else '')}capture,t:none,{trans},setvar:tx.n=+1,setvar:tx.rhs='%{{tx.rhs}}[%{{tx.path}}/%{{tx.1}}]',setvar:tx.path='%{{tx.path}}>%{{tx.1}}',msg:fruit,logdata:'n=%{{tx.n}};capture=%{{tx.1}};path=%{{tx.path}};rhs=%{{tx.rhs}}'"
 s+=f'SecRule {selector} "@rx {pat}" "{actions}"\n'
 for phase in (1,2,3,5):
  s+=f'SecAction "id:{215020+phase},phase:{phase},pass,log,msg:phase{phase},logdata:\'n=%{{tx.n}};capture=%{{tx.1}};path=%{{tx.path}};rhs=%{{tx.rhs}}\'"\n'
 (p/f'{name}.conf').write_text(s)
(p/'cases.txt').write_text('\n'.join(['original']+list(configs))+'\n')
s='''SecRuleEngine On
SecAuditEngine Off
SecRule REQUEST_URI "@streq /fruit" "id:215090,phase:1,pass,log,msg:uri"
SecRule REQUEST_METHOD "@streq quince" "id:215091,phase:1,pass,log,msg:method"
SecRule RESPONSE_STATUS "@streq 200" "id:215092,phase:3,pass,log,msg:status"
'''
(p/'adapter.conf').write_text(s)
with (p/'cases.txt').open('a') as f:f.write('adapter\n')
