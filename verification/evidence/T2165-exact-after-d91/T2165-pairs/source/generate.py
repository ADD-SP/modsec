from pathlib import Path
p=Path(__file__).resolve().parent.parent/'inputs'
public='''SecRuleEngine On
SecRequestBodyAccess On
SecRule ARGS_GET:crate "@rx ^(Nectarine|Apricot)$" "id:216321,phase:1,pass,log,capture,t:none,msg:fruit,setvar:TX.path=%{TX.path}/%{TX.1},logdata:'%{TX.path}'"
SecAction "id:216322,phase:2,pass,log,msg:witness,logdata:'path=%{TX.path};c=%{TX.1}'"
'''
(p/'public.conf').write_text(public)
for name,key,fruits,mm,capture in [('ordinary','crate','Nectarine|Apricot',False,True),('altered','basket','Lychee|Papaya',False,True),('multimatch','crate','Nectarine|Apricot',True,True),('nocapture','crate','Nectarine|Apricot',False,False)]:
    opts=('capture,' if capture else '')+('multiMatch,' if mm else '')
    text='''SecRuleEngine On
SecRequestBodyAccess On
SecAction "id:216501,phase:1,pass,nolog,setvar:TX.path=seed,setvar:TX.pairs=start,setvar:TX.n=0"
SecRule REQUEST_METHOD "@streq GET" "id:216502,phase:1,pass,log,msg:method,logdata:'%{REQUEST_METHOD}'"
SecRule REQUEST_URI "@beginsWith /crate" "id:216503,phase:1,pass,log,msg:uri,logdata:'%{REQUEST_URI}'"
'''
    text+=f'''SecRule ARGS_GET:{key} "@rx ^({fruits})$" "id:216510,phase:1,pass,log,{opts}t:none,msg:fruit,setvar:TX.n=+1,setvar:TX.path=%{{TX.path}}/%{{TX.1}},setvar:TX.pairs=%{{TX.pairs}}[%{{TX.n}}:%{{TX.1}}],logdata:'n=%{{TX.n}};path=%{{TX.path}};pairs=%{{TX.pairs}};c=%{{TX.1}}'"\n'''
    for phase,i in [(1,216511),(2,216512),(5,216515)]:
        text+=f'''SecAction "id:{i},phase:{phase},pass,log,msg:witness,logdata:'n=%{{TX.n}};path=%{{TX.path}};pairs=%{{TX.pairs}};c=%{{TX.1}}'"\n'''
    text+='''SecRule RESPONSE_STATUS "@streq 200" "id:216504,phase:3,pass,log,msg:status,logdata:'%{RESPONSE_STATUS}'"\n'''
    (p/(name+'.conf')).write_text(text)
uris=['/crate?crate=Nectarine&crate=Apricot','/crate?different=Apricot','/crate?crate=Nectarine','/crate?crate=Apricot','/crate?crate=Apricot&crate=Nectarine','/crate?crate=Nectarine&crate=Apricot&crate=Nectarine','/crate?crate=Apricot&crate=Apricot','/crate?crate=Plum&crate=Apricot&crate=Nectarine','/crate?crate=Nectarine&crate=Plum&crate=Apricot','/crate?crate=Nectarine&other=Pear&crate=Apricot','/crate?crate=Plum','/crate?crate=','/crate?crate=Nectarine&crate=Nectarine&crate=Nectarine','/crate?crate=Apricot&crate=Nectarine&crate=Apricot','/crate?crate=Apricot&crate=Plum','/crate?different=Apricot']
(p/'crate.uris').write_text('\n'.join(uris)+'\n')
(p/'basket.uris').write_text('\n'.join(u.replace('crate=','basket=').replace('Nectarine','Lychee').replace('Apricot','Papaya') for u in uris)+'\n')
