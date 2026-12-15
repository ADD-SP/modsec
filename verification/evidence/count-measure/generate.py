from pathlib import Path
p=Path(__file__).parent
(p/'fixtures').mkdir(exist_ok=True)
for target,label in [('&REQUEST_HEADERS','headers'),('&REQUEST_HEADERS:X-Apple','selected'),('&TX:apple','tx'),('&REQUEST_HEADERS_NAMES','names'),('&REQUEST_HEADERS_NAMES:X-Apple','selected_names')]:
    lines=['SecRuleEngine On','SecRequestBodyAccess On',
           'SecAction "id:100,phase:1,pass,nolog,setvar:tx.operand=1,setvar:tx.hexoperand=31"',
           'SecRule REQUEST_HEADERS:X-Apple "@streq apple" "id:101,phase:1,pass,nolog,setvar:tx.apple=apple"',
           'SecRule REQUEST_HEADERS:X-Pear "@streq pear" "id:102,phase:1,pass,nolog,setvar:tx.apple=pear,setvar:tx.pear=pear"']
    ident=200
    for transform in ['none','hexEncode']:
        for op in ['@streq 0','@streq 1','@streq 2','@streq 00','@streq 01','@streq 02','@streq 30','@streq 31','@streq 32','@streq %{tx.operand}','@streq %{tx.hexoperand}','@eq 1','@eq 01','@eq 31']:
            lines.append(f'SecRule {target} "{op}" "id:{ident},phase:1,pass,log,t:none,t:{transform},msg:\'pear-{transform}-{op}\',logdata:\'%{{MATCHED_VAR}}\',setvar:tx.label=pear"')
            ident+=1
    lines.append(f'SecRule {target} "@streq 1" "id:280,phase:1,pass,log,t:none,t:hexEncode,t:none,msg:\'plum-reset\',logdata:\'%{{MATCHED_VAR}}\'"')
    lines.extend([
        'SecRule TX:label "@streq pear" "id:300,phase:1,pass,log,msg:\'apple-later\',logdata:\'%{tx.label}\'"',
        'SecRule TX:label "@streq pear" "id:301,phase:2,pass,log,msg:\'pear-phase-two\',logdata:\'%{tx.label}\'"',
        'SecRule TX:label "@streq pear" "id:302,phase:2,pass,nolog,msg:\'plum-not-retained\'"'
    ])
    (p/'fixtures'/f'{label}.conf').write_text('\n'.join(lines)+'\n')

    control = ['SecRuleEngine On','SecRequestBodyAccess On'] + lines[3:5] + [
        f'SecRule {target} "@streq 1" "id:400,phase:1,pass,log,t:none,msg:\'apple-one\',setvar:tx.label=pear"',
        'SecRule TX:label "@streq pear" "id:401,phase:1,pass,log,msg:\'pear-later\',logdata:\'%{tx.label}\'"',
        'SecRule TX:label "@streq pear" "id:402,phase:2,pass,log,msg:\'plum-later\',logdata:\'%{tx.label}\'"'
    ]
    (p/'fixtures'/f'{label}_retention.conf').write_text('\n'.join(control)+'\n')
