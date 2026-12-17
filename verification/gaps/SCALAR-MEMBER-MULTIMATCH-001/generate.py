from pathlib import Path
p=Path(__file__).parent
(p/'uris.txt').write_text('/DAMSON?gate=open\n/DAMSON?gate=closed\n/damson?gate=open\n/Damson?gate=open\n/plum?gate=open\n/DAMSON?gate=open\n/ORCHARD/damson?gate=open\n')
(p/'published.conf').write_text('''SecRuleEngine On
SecAuditEngine Off
SecRule REQUEST_METHOD "@streq GET" "id:942301,phase:1,pass,log,msg:'parent',chain,t:none"
SecRule REQUEST_URI "@rx DAMSON|damson" "multiMatch,t:none,t:lowercase,setvar:tx.n=+1"
SecAction "id:942302,phase:1,pass,log,msg:'count=%{tx.n}'"
''')
for variant in ['terminal','interior','return','identity','single','string','two']:
    transforms={'return':'t:none,t:lowercase,t:uppercase','identity':'t:none,t:lowercase,t:lowercase','single':'t:none,t:lowercase'}.get(variant,'t:none,t:lowercase')
    multi='' if variant=='single' else 'multiMatch,'
    capture='' if variant=='string' else 'capture,'
    op='@contains damson' if variant=='string' else '@rx (DAMSON|damson)'
    chained=variant not in ['terminal','string']
    body=f'''SecRuleEngine On
SecAuditEngine Off
SecAction "id:952300,phase:1,pass,nolog,setvar:tx.n=0,setvar:tx.child=0"
SecRule REQUEST_METHOD "@streq GET" "id:952301,phase:1,pass,log,msg:parent,logdata:'n=%{{tx.n}};path=%{{tx.path}};capture=%{{tx.1}};child=%{{tx.child}}',chain,t:none"
SecRule REQUEST_URI "{op}" "{multi}{capture}{transforms},setvar:tx.n=+1,setvar:tx.path=%{{tx.path}}/%{{MATCHED_VAR}}{',chain' if chained else ''}"
'''
    if variant=='two':
        body+='SecRule REQUEST_URI "@rx (DAMSON|damson)" "multiMatch,capture,t:none,t:lowercase,setvar:tx.n=+1,setvar:tx.path=%{tx.path}/%{MATCHED_VAR},chain"\n'
    if chained:
        body+='SecRule ARGS_GET:gate "@streq open" "t:none,setvar:tx.child=+1"\n'
    for phase,id in [(1,952302),(2,952303)]:
        body+=f'''SecAction "id:{id},phase:{phase},pass,log,msg:readback,logdata:'n=%{{tx.n}};path=%{{tx.path}};capture=%{{tx.1}};child=%{{tx.child}}'"\n'''
    (p/f'{variant}.conf').write_text(body)
