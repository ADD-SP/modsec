from pathlib import Path
r=Path(__file__).resolve().parent
(r/'fixtures').mkdir(exist_ok=True)
def save(n,s): (r/'fixtures'/f'{n}.conf').write_text(s.strip()+'\n')
save('public-original', '\n'.join(['SecRuleEngine On', 'SecRule REQUEST_HEADERS:X-Fruit1 "@streq pear" "id:976900,phase:1,pass,chain"', 'SecAction "id:976901,phase:1,pass,log,msg:\'lemon\'"']))
save('public-two-tail', '''SecRuleEngine On
SecRule REQUEST_HEADERS:X-Orchard "@streq nectarine" "id:917421,phase:1,pass,log,msg:'starter-apricot',setvar:TX.fruit=apricot,chain"
SecAction "id:917422,phase:1,pass,log,msg:'guava [%{TX.fruit}]',setvar:TX.action=guava"
SecAction "id:917423,phase:2,pass,log,msg:'read [%{TX.fruit}]/[%{TX.action}]/[%{TX.child}]',setvar:TX.saved=%{TX.fruit}"
''')
starter='SecRule ARGS_GET:fruit "@streq apple" "id:918701,phase:1,pass,log,msg:\'apple [%{TX.child}]/[%{TX.action}]\',logdata:\'fruit=%{TX.fruit};child=%{TX.child};action=%{TX.action}\',setvar:TX.fruit=apple,chain"'
action='SecAction "id:918702,phase:1,pass,log,msg:\'guava [%{TX.fruit}]/[%{TX.child}]\',setvar:TX.action=guava,setvar:TX.copy=%{TX.child}"'
action2='SecAction "id:918703,phase:1,pass,log,msg:\'pear [%{TX.child}]/[%{TX.middle}]/[%{TX.action}]\',setvar:TX.second=pear"'
child='SecRule ARGS_GET:child "@streq melon" "t:none,setvar:TX.child=melon,setvar:TX.child_saw=%{TX.action}"'
mid='SecRule ARGS_GET:middle "@streq plum" "t:none,setvar:TX.middle=plum,chain"'
read='SecAction "id:918704,phase:2,pass,log,msg:\'read [%{TX.fruit}]/[%{TX.child}]/[%{TX.action}]/[%{TX.child_saw}]/[%{TX.copy}]/[%{TX.middle}]/[%{TX.second}]\',setvar:TX.saved=%{TX.child}"'
later='SecRule TX:child "@streq melon" "id:918705,phase:1,pass,log,msg:\'later-melon [%{TX.action}]\',setvar:TX.later=melon"'
def named(n,*lines): save(n,'\n'.join(['SecRuleEngine On',*lines]))
named('named-one-action',starter,action,child,later,read)
named('named-two-actions',starter,action,action2,child,later,read)
named('named-three-links',starter,action,mid,action2,child,later,read)
named('named-completed',starter,child,action,later,read)
named('named-tail-only',starter,action,read)
for n,repl in [('invalid-pass','pass,'),('invalid-id','id:918709,'),('invalid-phase','phase:1,')]:
 named(n,starter,action,child.replace('"t:none,','"'+repl+'t:none,'),read)
# Same nondisruptive child alone cannot be silently treated as a standalone first-class rule.
named('invalid-orphan',child)
# Full-hit, child-miss, starter-miss, each middle miss, absent args, repeat hit.
rows=[('all-hit','GET','/fruit?fruit=apple&middle=plum&child=melon','nectarine','pear'),('child-miss','GET','/fruit?fruit=apple&middle=plum&child=kiwi','nectarine','pear'),('starter-miss','GET','/fruit?fruit=kiwi&middle=plum&child=melon','persimmon','plum'),('middle-miss','GET','/fruit?fruit=apple&middle=kiwi&child=melon','nectarine','pear'),('absent','GET','/fruit','-','-'),('all-miss','GET','/fruit?fruit=kiwi&middle=kiwi&child=kiwi','persimmon','plum'),('repeat-hit','GET','/fruit?fruit=apple&middle=plum&child=melon','nectarine','pear')]
(r/'inputs.tsv').write_text('\n'.join('\t'.join(x) for x in rows)+'\n')
# Explicit reconstruction, NOT recovered original #7766736846 file.
pub=(r/'fixtures/public-two-tail.conf').read_text().splitlines()
pub.insert(3, 'SecRule ARGS_GET:child "@streq melon" "t:none,setvar:TX.child=melon"')
save('public-reconstructed-child-after-action', '\n'.join(pub))
named('ordinary-default-phase','SecRule ARGS_GET:fruit "@streq apple" "id:918706,pass,log,msg:\'default-apple\',setvar:TX.fruit=apple"')
for old,new in [('invalid-id','child-id'),('invalid-phase','child-phase')]:
 (r/'fixtures'/f'{new}.conf').write_text((r/'fixtures'/f'{old}.conf').read_text())
 (r/'fixtures'/f'{old}.conf').unlink()
