from pathlib import Path
p=Path(__file__).parent
(p/'inputs.txt').write_text('''/fruit?a=PeAr&b=PeAr
/fruit?a=ApPlE&b=PeAr
/fruit?a=ApPlE&b=APPLE
/fruit?a=banana&b=PeAr
/fruit?empty=
/fruit?a=PeAr&b=PeAr
/fruit?a=ApPlE&b=PeAr
''')
base='SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n'
tail='''SecAction "id:190,phase:1,pass,log,msg:'plum',logdata:'plum-data',setvar:TX.observed=plum"
SecRule TX:hit "@streq quince" "id:200,phase:2,pass,log,msg:'lime',logdata:'lime-data',setvar:TX.readback=quince"
'''
for name,three,operand,fruit in [('two_value',False,'%{MATCHED_VAR}','pear'),('two_name',False,'%{MATCHED_VAR_NAME}','ARGS:a'),('three_value',True,'%{MATCHED_VAR}','pear'),('three_name',True,'%{MATCHED_VAR_NAME}','ARGS:b'),('two_literal',False,'pear','pear'),('three_literal',True,'pear','pear')]:
 s=base+f'SecAction "id:90,phase:1,pass,nolog,setvar:TX.fruit={fruit}"\n'
 s+=f'SecRule ARGS:a "@streq {"apple" if three else "pear"}" "id:100,phase:1,pass,log,msg:\'apple\',logdata:\'apple-data\',t:none,t:lowercase,chain"\n'
 if three: s+='SecRule ARGS:b "@streq pear" "msg:\'pear\',logdata:\'pear-data\',t:none,t:lowercase,chain"\n'
 s+=f'SecRule TX:fruit "@streq {operand}" "msg:\'grape\',logdata:\'grape-data\',t:none,setvar:TX.hit=quince"\n'
 s+=tail
 (p/'rules'/f'{name}.conf').write_text(s)
# These first four lines are byte-identical to the old protected TX member configuration.
protected='''SecRuleEngine On
SecAction "id:911029,phase:1,pass,nolog,setvar:TX.fruit=pear"
SecRule REQUEST_METHOD "@streq GET" "id:911030,phase:1,pass,chain"
SecRule TX:fruit "@streq %{MATCHED_VAR}" "setvar:TX.unexpected=value"
'''
(p/'rules'/'protected_tx.conf').write_text(protected)
(p/'rules'/'protected_count.conf').write_text(protected.replace('SecRule TX:fruit','SecRule &TX:fruit'))
(p/'rules'/'minimal.conf').write_text('''SecRuleEngine On
SecAction "id:90,phase:1,pass,nolog,setvar:TX.fruit=pear"
SecRule ARGS:a "@streq pear" "id:100,phase:1,pass,log,msg:'apple',chain"
SecRule TX:fruit "@streq %{MATCHED_VAR}" "setvar:TX.hit=quince"
''')
(p/'rules'/'independent.conf').write_text(base+'''SecAction "id:90,phase:1,pass,nolog,setvar:TX.fruit=pear"
SecRule ARGS:a "@streq pear" "id:100,phase:1,pass,log,msg:'apple',t:lowercase"
SecRule TX:fruit "@streq %{MATCHED_VAR}" "id:110,phase:1,pass,log,msg:'grape',setvar:TX.later=quince"
'''+tail)
(p/'rules'/'standalone.conf').write_text(base+'''SecAction "id:90,phase:1,pass,nolog,setvar:TX.fruit=pear"
SecRule TX:fruit "@streq %{MATCHED_VAR}" "id:110,phase:1,pass,log,msg:'grape',setvar:TX.hit=quince"
'''+tail)
with (p/'inputs.txt').open('a') as f: f.write('/fruit?a=pear&b=pear\n')
for name,source,old,new in [('two_value_miss','two_value','TX.fruit=pear','TX.fruit=plum'),('three_value_miss','three_value','TX.fruit=pear','TX.fruit=plum'),('two_name_miss','two_name','TX.fruit=ARGS:a','TX.fruit=ARGS:z'),('three_name_miss','three_name','TX.fruit=ARGS:b','TX.fruit=ARGS:z')]:
 (p/'rules'/f'{name}.conf').write_text((p/'rules'/f'{source}.conf').read_text().replace(old,new))
for name,operand,value in [('three_tx_value','%{MATCHED_VAR}','pear'),('three_tx_name','%{MATCHED_VAR_NAME}','TX:fruit')]:
 (p/'rules'/f'{name}.conf').write_text(base+f'''SecAction "id:90,phase:1,pass,nolog,setvar:TX.fruit=PeAr,setvar:TX.target={value}"
SecRule ARGS:a "@streq apple" "id:100,phase:1,pass,log,msg:'apple',t:none,t:lowercase,chain"
SecRule TX:fruit "@streq pear" "t:none,t:lowercase,chain"
SecRule TX:target "@streq {operand}" "t:none,setvar:TX.hit=quince"
'''+tail)
# Another ordinary string operator, with a value that contains but does not equal pear.
(p/'rules'/'two_contains.conf').write_text((p/'rules'/'two_value.conf').read_text().replace('TX.fruit=pear','TX.fruit=pearplum').replace('SecRule TX:fruit "@streq','SecRule TX:fruit "@contains'))
