from pathlib import Path
root=Path(__file__).parent/'fixtures'
values=['PEAR','pear','50454152','70656172','3530343534313532','3730363536313732',' PEAR ',' pear ','205045415220','207065617220','323035303435343135323230','323037303635363137323230']
for group,base in [('before',710000),('between',720000),('after',730000)]:
    lines=[]
    for target in ['REQUEST_METHOD','ARGS:fruit']:
        for reset in [False,True]:
            for value in values:
                base+=1
                lines.append(f'SecRule {target} "@streq {value}" "id:{base},phase:1,pass,log,{"t:none," if reset else ""}msg:\'{group}:{target}:{"reset" if reset else "default"}:{value}\',logdata:\'%{{MATCHED_VAR}}\'"\n')
    (root/f'{group}.conf').write_text(''.join(lines))
(root/'engine.conf').write_text('SecRuleEngine On\n')
for name,actions in [('lower','t:lowercase'),('hex','t:hexEncode'),('trim','t:trim'),('reset_hex','t:none,t:hexEncode')]:
    (root/f'{name}.conf').write_text(f'SecDefaultAction "phase:1,pass,log,{actions}"\n')
(root/'invalid.conf').write_text('SecDefaultAction "phase:1,pass,log,t:fruitUnknown"\n')
for name,units in [('lower_hex',['lower','hex']),('hex_lower',['hex','lower']),('hex_hex',['hex','hex']),('lower_reset_hex',['lower','reset_hex']),('trim_hex',['trim','hex'])]:
    paths=['engine','before',units[0],'between',units[1],'after']
    (root/f'combined_{name}.conf').write_bytes(b''.join((root/f'{p}.conf').read_bytes() for p in paths))
for name,units in [('lower_hex',['lower','hex']),('hex_lower',['hex','lower']),('hex_hex',['hex','hex']),('lower_reset_hex',['lower','reset_hex']),('trim_hex',['trim','hex']),('hex_trim',['hex','trim'])]:
    first=b''.join((root/f'{p}.conf').read_bytes() for p in ['engine','before',units[0],'between'])
    second=b''.join((root/f'{p}.conf').read_bytes() for p in [units[1],'after'])
    (root/f'{name}_unit1.conf').write_bytes(first)
    (root/f'{name}_unit2.conf').write_bytes(second)
    (root/f'combined_{name}.conf').write_bytes(first+second)
(root/'rule_hex.conf').write_text('''SecRule REQUEST_METHOD "@streq 3730363536313732" "id:740001,phase:1,pass,log,t:hexEncode,msg:'local:method:append',logdata:'%{MATCHED_VAR}'"
SecRule REQUEST_METHOD "@streq 50454152" "id:740002,phase:1,pass,log,t:none,t:hexEncode,msg:'local:method:reset_hex',logdata:'%{MATCHED_VAR}'"
SecRule ARGS:fruit "@streq 323037303635363137323230" "id:740003,phase:1,pass,log,t:hexEncode,msg:'local:arg:append',logdata:'%{MATCHED_VAR}'"
SecRule ARGS:fruit "@streq 205045415220" "id:740004,phase:1,pass,log,t:none,t:hexEncode,msg:'local:arg:reset_hex',logdata:'%{MATCHED_VAR}'"
SecRule REQUEST_METHOD "@streq 50454152" "id:740005,phase:1,pass,log,t:lowercase,t:none,t:hexEncode,msg:'local:method:mid_reset_hex',logdata:'%{MATCHED_VAR}'"
''')
