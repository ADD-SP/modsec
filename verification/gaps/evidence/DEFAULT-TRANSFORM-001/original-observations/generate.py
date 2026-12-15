from pathlib import Path
p=Path(__file__).parent
cases={
'bare': ('', ''),
'once': ('', 't:hexEncode,'),
'twice': ('', 't:hexEncode,t:hexEncode,'),
'default_only': ('SecDefaultAction "phase:1,pass,log,t:hexEncode"\n', ''),
'default_lower_explicit_hex': ('SecDefaultAction "phase:1,pass,log,t:lowercase"\n', 't:hexEncode,'),
'default_hex_explicit_hex': ('SecDefaultAction "phase:1,pass,log,t:hexEncode"\n', 't:hexEncode,'),
'default_hex_reset_hex': ('SecDefaultAction "phase:1,pass,log,t:hexEncode"\n', 't:none,t:hexEncode,'),
'default_hex_hex_reset': ('SecDefaultAction "phase:1,pass,log,t:hexEncode"\n', 't:hexEncode,t:none,'),
'default_hex_hex_reset_hex': ('SecDefaultAction "phase:1,pass,log,t:hexEncode"\n', 't:hexEncode,t:none,t:hexEncode,'),
'default_hex_reset': ('SecDefaultAction "phase:1,pass,log,t:hexEncode"\n', 't:none,'),
'default_phase2_hex_explicit_hex': ('SecDefaultAction "phase:2,pass,log,t:hexEncode"\n', 't:hexEncode,'),
'default_lower_hex_lower': ('SecDefaultAction "phase:1,pass,log,t:lowercase"\n', 't:hexEncode,t:lowercase,'),
'default_lower_lower_hex': ('SecDefaultAction "phase:1,pass,log,t:lowercase"\n', 't:lowercase,t:hexEncode,'),
}
for i,(name,(default,transforms)) in enumerate(cases.items(),7100):
 text='SecRuleEngine On\n'+default+f'SecRule REQUEST_HEADERS:X-Fruit "@rx ^.*$" "id:{i},phase:1,pass,log,{transforms}msg:\'{name}\',logdata:\'%{{MATCHED_VAR}}\'"\n'
 (p/(name+'.conf')).write_text(text)
extra={
'order_upper_hex':('SecDefaultAction "phase:1,pass,log,t:lowercase"\n','t:uppercase,t:hexEncode,'),
'order_hex_upper':('SecDefaultAction "phase:1,pass,log,t:lowercase"\n','t:hexEncode,t:uppercase,'),
'phase1_lower_phase2_upper':('SecDefaultAction "phase:1,pass,log,t:lowercase"\nSecDefaultAction "phase:2,pass,log,t:uppercase"\n','t:hexEncode,'),
}
for i,(name,(default,transforms)) in enumerate(extra.items(),7120):
 (p/(name+'.conf')).write_text('SecRuleEngine On\n'+default+f'SecRule REQUEST_HEADERS:X-Fruit "@rx ^.*$" "id:{i},phase:1,pass,log,{transforms}msg:\'{name}\',logdata:\'%{{MATCHED_VAR}}\'"\n')
(p/'default_declared_after.conf').write_text('SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit "@rx ^.*$" "id:7123,phase:1,pass,log,t:hexEncode,msg:\'default_declared_after\',logdata:\'%{MATCHED_VAR}\'"\nSecDefaultAction "phase:1,pass,log,t:lowercase"\n')
(p/'unknown_transform.conf').write_text('SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit "@rx ^.*$" "id:7124,phase:1,pass,log,t:fruitLabelUnknown,msg:\'unknown_transform\'"\n')
