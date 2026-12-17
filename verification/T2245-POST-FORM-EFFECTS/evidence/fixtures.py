from pathlib import Path
p=Path(__file__).parent/'fixtures'
# Exactly reconstruct the two ordinary POST rule texts disclosed in #1068,
# comment 7799549577 generate.py/extend.py (no other historical scenarios).
ordinary="""SecRuleEngine On
SecRequestBodyAccess On
SecRule REQUEST_METHOD "@streq POST" "id:223400,phase:1,pass,log,msg:'method-known'"
SecRule REQUEST_URI "@beginsWith /grove" "id:223401,phase:1,pass,log,msg:'uri-known'"
SecAction "id:223420,phase:2,pass,nolog,setvar:TX.hits=0,setvar:TX.labels=seed"
SecRule ARGS_POST:crate_red "@rx ^(APRICOT|GUAVA)$" "id:223421,phase:2,pass,log,msg:'fruit-member',logdata:'%{MATCHED_VAR}|%{MATCHED_VAR_NAME}',setvar:TX.hits=+1,setvar:TX.labels=%{TX.labels}-%{MATCHED_VAR}"
SecRule TX:labels "@rx .+" "id:223422,phase:2,pass,log,msg:'fruit-witness',logdata:'%{TX.hits}|%{TX.labels}|%{TX.1}'"
"""
capture="""SecRuleEngine On
SecRequestBodyAccess On
SecAction "id:223450,phase:2,pass,nolog,setvar:TX.labels=seed"
SecRule ARGS_POST:crate_red "@rx ^(APRICOT|GUAVA)$" "id:223451,phase:2,pass,log,capture,msg:'exact-capture',setvar:TX.labels=%{TX.labels}-%{TX.1}"
SecRule &ARGS_POST:/^crate_/ "@eq 3" "id:223452,phase:2,pass,log,msg:'count-after-capture',setvar:TX.count=%{MATCHED_VAR},setvar:TX.name=%{MATCHED_VAR_NAME}"
SecRule TX:labels "@rx .+" "id:223453,phase:2,pass,log,msg:'different-rule-witness',logdata:'%{TX.labels}|%{TX.0}|%{TX.1}|%{TX.count}|%{TX.name}'"
"""
(p/'public_literal.conf').write_text(ordinary)
(p/'public_capture_then_count.conf').write_text(capture)
bodies=[
'crate_red=APRICOT&crate_red=&crate_red=GUAVA&other=PEACH',
'crate_red=GUAVA&crate_red=&crate_red=APRICOT&other=PEACH',
'crate_red=APRICOT&crate_red=&crate_red=APRICOT&other=PEACH',
'crate_red=APRICOT&crate_red=GUAVA&other=PEACH',
'crate_red=APRICOT','crate_red=GUAVA','crate_red=PEACH&crate_red=&other=GUAVA',
'crate_red=','other=APRICOT','',
'crate_red=APRICOT&crate_red=&crate_red=GUAVA&other=PEACH',
]
(p/'public.tsv').write_text(''.join('POST\t/grove\t'+b+'\n' for b in bodies))
# Alter fruit labels, key, IDs and URI. Additional ordinary witnesses measure
# existence vs explicit empty, names/counts, capture state and later phase 5.
for mode in ['form','query']:
 for style,src in [('ordinary',ordinary),('capture',capture)]:
  s=src.replace('crate_','basket_').replace('red','blue').replace('APRICOT','PLUM').replace('GUAVA','LYCHEE').replace('PEACH','FIG').replace('/grove','/orchard')
  for i in range(400,454): s=s.replace(str(223000+i),str(224000+i))
  family='ARGS_POST' if mode=='form' else 'ARGS_GET'
  if mode=='query':s=s.replace('ARGS_POST','ARGS_GET').replace('phase:2','phase:1').replace('@streq POST','@streq GET')
  phase=2 if mode=='form' else 1
  s+=f"""SecRule &{family}:basket_blue "@eq 0" "id:224460,phase:{phase},pass,log,msg:'absent'"
SecRule &{family}:basket_blue "@eq 1" "id:224461,phase:{phase},pass,log,msg:'single'"
SecRule {family}:basket_blue "@rx ^$" "id:224462,phase:{phase},pass,log,msg:'empty-member',logdata:'%{{MATCHED_VAR_NAME}}'"
SecRule {family}_NAMES "@streq basket_blue" "id:224463,phase:{phase},pass,log,msg:'name',logdata:'%{{MATCHED_VAR}}|%{{MATCHED_VAR_NAME}}'"
SecRule TX:labels "@rx .+" "id:224464,phase:5,pass,log,msg:'later',logdata:'%{{TX.labels}}|%{{TX.0}}|%{{TX.1}}|%{{TX.count}}|%{{TX.name}}'"
"""
  (p/f'{mode}_{style}.conf').write_text(s)
 vals=[b.replace('crate_','basket_').replace('red','blue').replace('APRICOT','PLUM').replace('GUAVA','LYCHEE').replace('PEACH','FIG') for b in bodies]
 (p/f'{mode}.tsv').write_text(''.join(('POST\t/orchard\t'+b if mode=='form' else 'GET\t/orchard?'+b+'\t')+'\n' for b in vals))
