from pathlib import Path
p=Path(__file__).parent
minimal=(p/'cases/minimal-unbound.conf').read_text()
(p/'cases/minimal-bound.conf').write_text(minimal.replace('SecRuleEngine On\n','SecRuleEngine On\nSecAction "id:963000,phase:1,pass,log,initcol:resource=fig-crate,msg:\'bind\'"\n'))
(p/'cases/altered.conf').write_text(minimal.replace('seed','pulp').replace('fig','mango').replace('kiwi','pear').replace('963','973'))
base='''SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:974001,phase:1,pass,log,setvar:RESOURCE.pulp=plum,msg:'write-plum'"
SecRule REQUEST_METHOD "@streq PUT" "id:974002,phase:1,pass,log,setvar:RESOURCE.pulp=pear,msg:'write-pear'"
SecRule REQUEST_METHOD "@streq PATCH" "id:974003,phase:1,pass,log,setvar:RESOURCE.pulp=%{TX.absent},msg:'write-empty'"
SecRule REQUEST_METHOD "@streq OPTIONS" "id:974013,phase:1,pass,log,setvar:RESOURCE.pulp=kiwi,msg:'write-kiwi'"
SecAction "id:974004,phase:1,pass,log,msg:'read',logdata:'%{RESOURCE:pulp}'"
SecRule &RESOURCE:pulp "@eq 0" "id:974005,phase:1,pass,log,msg:'absent'"
SecRule &RESOURCE:pulp "@eq 1" "id:974006,phase:1,pass,log,msg:'present'"
SecRule RESOURCE:pulp "@streq plum" "id:974007,phase:1,pass,log,msg:'plum'"
SecRule RESOURCE:pulp "@streq pear" "id:974008,phase:1,pass,log,msg:'pear'"
SecRule RESOURCE:pulp "@rx ^$" "id:974009,phase:1,pass,log,msg:'empty'"
SecRule RESOURCE:pulp "!@streq plum" "id:974010,phase:1,pass,log,msg:'not-plum'"
SecRule RESOURCE:pulp "@streq pear" "id:974011,phase:2,pass,log,msg:'later-pear'"
SecAction "id:974012,phase:2,pass,log,msg:'later-read',logdata:'%{RESOURCE.pulp}'"
SecRule RESOURCE:pulp "@streq kiwi" "id:974014,phase:1,pass,log,msg:'kiwi'"
SecRule RESOURCE:pulp "@streq kiwi" "id:974015,phase:2,pass,log,msg:'later-kiwi'"
SecRule REQUEST_METHOD "@streq GET" "id:974020,phase:1,pass,log,msg:'method-GET'"
SecRule REQUEST_URI "@beginsWith /orchard/" "id:974021,phase:1,pass,log,msg:'uri-orchard'"
'''
(p/'cases/sequence.conf').write_text(base)
bind='SecRule REQUEST_HEADERS:X-Bucket "@streq lime" "id:974000,phase:1,pass,log,initcol:resource=lime-crate,msg:\'select-lime\'"\n'
(p/'cases/selection.conf').write_text(base.replace('SecRuleEngine On\n','SecRuleEngine On\n'+bind))
for name,actions in [('computed-empty','setvar:TX.bucket=%{TX.absent},initcol:resource=%{TX.bucket}'),('missing-tx','initcol:resource=%{TX.missing}')]:
 select=f'SecRule REQUEST_HEADERS:X-Bucket "@streq lime" "id:974000,phase:1,pass,log,{actions},msg:\'select\'"\n'
 (p/f'cases/{name}.conf').write_text(base.replace('SecRuleEngine On\n','SecRuleEngine On\n'+select))
rows=['case\ttx\tmethod\turi\tbucket']
for case in ['minimal-unbound','minimal-bound','altered']:
 for i in range(3): rows.append(f'{case}\t{i}\tGET\t/orchard/fig?q=apricot&q=papaya\t-')
for case in ['sequence','selection']:
 for i,(method,bucket) in enumerate([('GET','-'),('POST','-'),('GET','-'),('PUT','-'),('GET','-'),('GET','lime'),('OPTIONS','lime'),('GET','lime'),('GET','-'),('PATCH','-'),('GET','-')]): rows.append(f'{case}\t{i}\t{method}\t/orchard/plum\t{bucket}')
for case in ['computed-empty','missing-tx']:
 for i,(method,bucket) in enumerate([('POST','-'),('GET','lime'),('GET','-')]): rows.append(f'{case}\t{i}\t{method}\t/orchard/plum\t{bucket}')
(p/'inputs.tsv').write_text('\n'.join(rows)+'\n')
