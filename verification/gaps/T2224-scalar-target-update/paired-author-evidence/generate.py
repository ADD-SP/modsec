from pathlib import Path
import re,hashlib
root=Path(__file__).parent
f=root/'fixtures'
minimal=re.search(r'```apache\n(.*?)```',(root/'comment.txt').read_text(),re.S)[1]
assert (f/'minimal.conf').read_bytes()==minimal.encode()
base="""SecRuleEngine On
SecRequestBodyAccess On
SecResponseBodyAccess On
SecResponseBodyMimeType text/plain
SecAction "id:427610,phase:1,pass,nolog,setvar:TX.fruit=fig,setvar:TX.hits=0,setvar:TX.last=none"
SecRule ARGS_GET:seed "@streq guava" "id:427609,phase:1,pass,nolog,setvar:TX.fruit=guava"
SecRule TX:fruit "@streq guava" "id:427611,phase:2,pass,log,msg:'guava-ledger',tag:'fruit-tag',ver:'fruit-v1',rev:'9',setvar:TX.hits=+1,setvar:TX.last=%{MATCHED_VAR_NAME}/%{MATCHED_VAR},logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}|%{MATCHED_VARS_NAMES}|%{MATCHED_VARS}'"
UPDATE
SecRule TX:hits "@ge 0" "id:427612,phase:2,pass,log,msg:'fruit-total-p2',logdata:'%{TX.hits}|%{TX.last}'"
SecRule TX:hits "@ge 0" "id:427614,phase:4,pass,log,msg:'fruit-total-p4',logdata:'%{TX.hits}|%{TX.last}'"
"""
for name,target in [('ordinary','ARGS_GET:vine|ARGS_POST:crate'),('query','ARGS_GET:vine'),('form','ARGS_POST:crate'),('no-update',None)]:
    update="" if target is None else '\n'.join(f'SecRuleUpdateTargetByMsg \'guava-ledger\' "{t}"' for t in target.split('|'))
    (f/(name+'.conf')).write_text(base.replace('UPDATE',update))
(f/'changed.conf').write_text((f/'ordinary.conf').read_text().replace('guava','mango').replace('vine','branch').replace('crate','box').replace('fruit-tag','orchard-tag'))
(f/'absent-message.conf').write_text((f/'ordinary.conf').read_text().replace("ByMsg 'guava-ledger'","ByMsg 'absent-ledger'"))
rows=[
('public-minimal','/basket?vine=guava','crate=lychee'),
('both','/basket?seed=guava&vine=guava','crate=guava'),
('original','/basket?seed=guava','crate=fig'),
('query','/basket?vine=guava','crate=fig'),
('form','/basket','crate=guava'),
('neither','/basket?vine=fig','crate=fig'),
('query-dupe','/basket?vine=guava&vine=fig&vine=guava','crate=fig'),
('query-reverse','/basket?vine=fig&vine=guava&vine=guava','crate=fig'),
('form-dupe','/basket','crate=guava&crate=fig&crate=guava'),
('form-reverse','/basket','crate=fig&crate=guava&crate=guava'),
('wrong-source','/basket?crate=guava','vine=guava'),
('fresh-negative','/basket','crate=fig'),
('changed-both','/basket?seed=mango&branch=mango','box=mango'),
('changed-query-dupe','/basket?branch=mango&branch=fig&branch=mango','box=fig'),
('changed-form-dupe','/basket','box=mango&box=fig&box=mango'),
('changed-negative','/basket?branch=fig','box=fig'),
]
(root/'cases.tsv').write_text(''.join('\t'.join(x)+'\n' for x in rows))
(root/'configs.txt').write_text('minimal\nordinary\nquery\nform\nno-update\nchanged\nabsent-message\n')
print('minimal.conf verified public fenced bytes sha256='+hashlib.sha256(minimal.encode()).hexdigest())
