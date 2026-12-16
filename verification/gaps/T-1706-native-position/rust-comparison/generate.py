from pathlib import Path
root=Path(__file__).resolve().parent
base='SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n'
# All messages/data are literal; no interpolation observations.
post='''SecAction "id:190,phase:1,pass,log,msg:'plum',logdata:'plum-data',setvar:'tx.observed=plum'"
SecRule TX:hit "@streq kiwi" "id:200,phase:2,pass,log,msg:'lime',logdata:'lime-data',t:none"
SecRule TX:later "@streq mango" "id:201,phase:2,pass,log,msg:'melon',logdata:'melon-data',t:none"
'''
def starter():
 return 'SecRule ARGS:a "@streq apple" "id:100,phase:1,pass,log,msg:\'apple\',logdata:\'apple-data\',t:none,t:lowercase,chain"\n'
def final(target,op,transform='t:none'):
 return f'SecRule {target} "{op}" "{transform},setvar:\'tx.hit=kiwi\'"\n'
cases={
 'two_value': starter()+final('ARGS:b','@streq %{MATCHED_VAR}','t:none,t:lowercase'),
 'two_literal': starter()+final('ARGS:b','@streq apple','t:none,t:lowercase'),
 'two_name': starter()+final('ARGS:n','@streq %{MATCHED_VAR_NAME}'),
 'two_name_literal': starter()+final('ARGS:n','@streq ARGS:a'),
 'two_missing_target': starter()+final('ARGS:missing','@streq %{MATCHED_VAR}'),
 'two_missing_starter': starter().replace('ARGS:a','ARGS:missing')+final('ARGS:b','@streq %{MATCHED_VAR}'),
}
second='SecRule ARGS:b "@streq pear" "t:none,t:lowercase,chain"\n'
for name,target,operand in [
 ('three_value','ARGS:c','%{MATCHED_VAR}'),
 ('three_latest_literal','ARGS:c','pear'),
 ('three_starter_literal','ARGS:c','apple'),
 ('three_name','ARGS:n','%{MATCHED_VAR_NAME}'),
 ('three_name_latest_literal','ARGS:n','ARGS:b'),
 ('three_name_starter_literal','ARGS:n','ARGS:a'),
]: cases[name]=starter()+second+final(target,'@streq '+operand)
# Later ordinary rule uses memory after successful OR failed continuation.
for name,chain in [('later_matched',cases['three_value']),('later_failed',starter()+second+final('ARGS:c','@streq banana'))]:
 cases[name]=chain+'SecRule ARGS:later "@streq %{MATCHED_VAR}" "id:150,phase:1,pass,log,msg:\'grape\',logdata:\'grape-data\',t:none,setvar:\'tx.later=mango\'"\n'
# Fresh missing-context operand, plus literal empty-string witness.
cases['fresh_value']='SecRule ARGS:empty "@streq %{MATCHED_VAR}" "id:100,phase:1,pass,log,msg:\'apple\',logdata:\'apple-data\',t:none,setvar:\'tx.hit=kiwi\'"\n'
cases['fresh_name']=cases['fresh_value'].replace('%{MATCHED_VAR}','%{MATCHED_VAR_NAME}')
cases['fresh_literal']=cases['fresh_value'].replace('%{MATCHED_VAR}','')
inputs=[
 '/fruit?a=ApPlE&b=PeAr&c=pear&n=ARGS:b&later=pear&empty=',
 '/fruit?a=ApPlE&b=PeAr&c=apple&n=ARGS:a&later=pear&empty=',
 '/fruit?a=ApPlE&b=APPLE&c=pear&n=ARGS:a&later=apple&empty=',
 '/fruit?a=ApPlE&b=PeAr&c=ARGS:b&n=pear&later=pear&empty=',
 '/fruit?a=banana&b=PeAr&c=pear&n=ARGS:b&later=pear&empty=',
 '/fruit?empty=',
 '/fruit?a=ApPlE&b=PeAr&c=pear&n=ARGS:b&later=pear&empty=',
]
(root/'inputs.txt').write_text('\n'.join(inputs)+'\n')
for name,rules in cases.items(): (root/'rules'/f'{name}.conf').write_text(base+rules+post)
(root/'cases.txt').write_text('\n'.join(cases)+'\n')
