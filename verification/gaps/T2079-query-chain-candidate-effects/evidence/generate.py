from pathlib import Path
p=Path(__file__).parent
init='''SecRuleEngine On
SecRequestBodyAccess Off
SecAction "id:207900,phase:1,pass,nolog,setvar:tx.hits=0,setvar:tx.children=0,setvar:tx.labels=seed,setvar:tx.childlabel=none"
'''
member='SecRule ARGS_GET:fruit "@rx ^(pears|plums)$" "capture,setvar:tx.hits=+1,setvar:\'tx.labels=%{tx.labels}-%{tx.1}\',chain"\n'
meta="id:207901,phase:1,pass,log,msg:'chain',logdata:'hits=%{tx.hits};children=%{tx.children};labels=%{tx.labels};childlabel=%{tx.childlabel}'"
child='SecRule TX:hits "@eq 2" "setvar:tx.children=+1,setvar:\'tx.childlabel=%{tx.1}\'"\n'
obs='''SecRule REQUEST_METHOD "@streq GET" "id:207902,phase:1,pass,log,msg:'after',logdata:'hits=%{tx.hits};children=%{tx.children};labels=%{tx.labels};childlabel=%{tx.childlabel};capture=%{tx.1}'"
SecRule REQUEST_METHOD "@streq GET" "id:207903,phase:2,pass,log,msg:'phase2',logdata:'hits=%{tx.hits};children=%{tx.children};labels=%{tx.labels};childlabel=%{tx.childlabel};capture=%{tx.1}'"
'''
for name in ['starter','middle','later_miss']:
    if name=='starter': chain=member.replace('"capture,','"'+meta+',capture,')+child
    else:
        chain='SecRule REQUEST_METHOD "@streq GET" "'+meta+',chain"\n'+member
        if name=='middle': chain+=child
        else: chain+=child.replace("%{tx.1}\'\"", "%{tx.1}\',chain\"")+ 'SecRule ARGS_GET:gate "@streq pears" "setvar:tx.finished=1"\n'
    (p/'fixtures'/f'{name}.conf').write_text(init+chain+obs)
uris=['/fruit?fruit=pears&fruit=plums&gate=plums','/fruit?fruit=plums&fruit=pears&gate=plums','/fruit?fruit=pears&fruit=pears&gate=plums','/fruit?fruit=plums&fruit=plums&gate=plums','/fruit?fruit=pears&fruit=apple&fruit=plums&gate=plums','/fruit?fruit=pears&fruit=apple&gate=plums','/fruit?fruit=apple&fruit=apple&gate=plums','/fruit','/fruit?fruit=pears&fruit=plums&gate=pears','/fruit']
(p/'inputs.tsv').write_text(''.join(f'{n}\t{i}\t{u}\n' for n in ['starter','middle','later_miss'] for i,u in enumerate(uris)))
