from pathlib import Path
p=Path(__file__).parent/'fixtures'
# Finite plain synthetic query fields, no special parsing forms.
(p/'altered.tsv').write_text(''.join('GET\t/pantry?'+q+'\n' for q in [
'Crate_64=QUINCE','crate_64=QUINCE','CRATE_64=QUINCE','cRaTe_64=QUINCE',
'Crate_65=QUINCE&reserve=QUINCE','unrelated=QUINCE','Crate_64=PLUM',
'Crate_64=QUINCE&Crate_64=QUINCE','Crate_64=PLUM&crate_64=QUINCE',
'Crate_64=QUINCE&crate_64=PLUM','unrelated=QUINCE','Crate_64=QUINCE']))
for name,selector in [('lower','/^crate_/'),('upper','/^CRATE_/'),('mixed','/^CrAtE_/'),('literal','crate_64')]:
    (p/('altered_'+name+'.conf')).write_text('''SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:224400,phase:1,pass,log,msg:'method-control'"
SecRule REQUEST_URI "@beginsWith /pantry?" "id:224401,phase:1,pass,log,msg:'uri-control'"
SecAction "id:224402,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.saved=empty,setvar:TX.name=empty"
SecRule ARGS_GET:'''+selector+''' "@streq QUINCE" "id:224403,phase:1,pass,log,msg:'quince-basket',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}',setvar:TX.hits=+1,setvar:TX.saved=%{MATCHED_VAR},setvar:TX.name=%{MATCHED_VAR_NAME}"
SecRule &ARGS_GET:'''+selector+''' "@ge 0" "id:224404,phase:1,pass,log,msg:'quince-count',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}',setvar:TX.count=%{MATCHED_VAR}"
SecRule &ARGS_GET:'''+selector+''' "@eq 2" "id:224405,phase:1,pass,log,msg:'two-fields'"
SecRule TX:saved "@rx .+" "id:224406,phase:2,pass,log,msg:'later-quince',logdata:'%{TX.hits}|%{TX.saved}|%{TX.name}|%{TX.count}'"
''')
