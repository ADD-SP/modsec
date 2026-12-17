from pathlib import Path
p=Path(__file__).resolve().parent/'fixtures'
base=p.joinpath('new_capture_min.conf').read_text()
variants={
 'capture_no_seed':base.replace('SecRule REQUEST_METHOD "@rx ^(APRICOT|GUAVA)$" "id:208801,phase:1,pass,log,capture,msg:\'seed\',logdata:\'%{TX.0}|%{TX.1}\'"\n',''),
 'capture_miss':base.replace('@rx ^(GUAVA)$','@rx ^(LYCHEE)$'),
 'capture_absent':base.replace('TX:/^orchard_/','TX:/^missing_/'),
 'no_capture':base.replace("log,capture,msg:'selected'","log,msg:'selected'"),
 'capture_no_groups':base.replace('@rx ^(GUAVA)$','@rx ^GUAVA$'),
 'capture_two_groups':base.replace('@rx ^(GUAVA)$','@rx ^(GUA)(VA)$'),
 'capture_optional_group':base.replace('@rx ^(GUAVA)$','@rx ^(GUAVA)(LYCHEE)?$'),
 'capture_phase_two':base.replace('id:208802,phase:1','id:208802,phase:2'),
}
for name,text in variants.items():
 text += 'SecAction "id:208805,phase:2,pass,log,msg:\'final-captures\',logdata:\'%{TX.0}|%{TX.1}|%{TX.2}\'"\n'
 p.joinpath(name+'.conf').write_text(text)
# Matching action RHS and immediately following rule witness. Use same template for literal target control.
for target,name in [('TX:/^orchard_/','immediate_assignment'),('TX:orchard_11','immediate_literal')]:
 text=base.replace('TX:/^orchard_/',target).replace("msg:'selected',logdata:","setvar:TX.saved0=%{TX.0},setvar:TX.saved1=%{TX.1},msg:'selected',logdata:")
 witness='SecRule TX:saved1 "@rx .+" "id:208806,phase:1,pass,log,msg:\'immediate-assignment\',logdata:\'%{TX.saved0}|%{TX.saved1}\'"\n'
 text=text.replace('SecRule TX:1 "@streq GUAVA"',witness+'SecRule TX:1 "@streq GUAVA"')
 p.joinpath(name+'.conf').write_text(text)
# Capture GUAVA then reassign the same selected key to LYCHEE and capture in the next phase.
text=base.replace('SecRule TX:1 "@streq GUAVA"','SecAction "id:208807,phase:2,pass,nolog,setvar:TX.orchard_11=LYCHEE"\nSecRule TX:/^orchard_/ "@rx ^(LYCHEE)$" "id:208808,phase:2,pass,log,capture,msg:\'repeated-capture\',logdata:\'%{TX.0}|%{TX.1}\',setvar:TX.saved1=%{TX.1}"\nSecRule TX:saved1 "@streq LYCHEE" "id:208809,phase:2,pass,log,msg:\'repeated-assignment\',logdata:\'%{MATCHED_VAR}\'"\nSecRule TX:1 "@streq GUAVA"')
p.joinpath('capture_repeated_phase.conf').write_text(text)
# Prior two-group captures expose retention of higher groups when the new match has fewer.
seeded=base.replace('@rx ^(APRICOT|GUAVA)$','@rx ^(AP)(RICOT)$')
for suffix,expr in [('one_group','^(GUAVA)$'),('no_groups','^GUAVA$'),('optional_group','^(GUAVA)(LYCHEE)?$')]:
 text=seeded.replace('@rx ^(GUAVA)$','@rx '+expr)
 text += 'SecAction "id:208805,phase:2,pass,log,msg:\'final-captures\',logdata:\'%{TX.0}|%{TX.1}|%{TX.2}\'"\n'
 p.joinpath('prior_two_'+suffix+'.conf').write_text(text)
# Literal-key controls for selected group-shape variants.
for shape in ['capture_no_groups','capture_two_groups','capture_optional_group','prior_two_one_group','prior_two_no_groups','prior_two_optional_group']:
 p.joinpath(shape+'_literal.conf').write_text(p.joinpath(shape+'.conf').read_text().replace('TX:/^orchard_/','TX:orchard_11'))
