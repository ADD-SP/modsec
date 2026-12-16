from pathlib import Path
p=Path(__file__).parent/'fixtures'
mode='SecRuleEngine On\n'
orig='SecRule REQUEST_HEADERS:X-Fruit1 "@streq pear" "id:976900,phase:1,pass,chain"\n'
action='SecAction "id:976901,phase:1,pass,log,msg:\'lemon\'"\n'
p.joinpath('interrupted.conf').write_text(mode+orig+action)
starter='SecRule REQUEST_HEADERS:X-Fruit1 "@streq pear" "id:981100,phase:1,pass,log,msg:\'pear-starter\',setvar:tx.a=pear,chain"\n'
action='SecAction "id:981101,phase:1,pass,log,msg:\'lemon-action\',setvar:tx.c=lemon,logdata:\'a=%{tx.a};b=%{tx.b};c=%{tx.c}\'"\n'
readback='SecRule REQUEST_METHOD "@streq PATCH" "id:981102,phase:1,pass,log,msg:\'fig-downstream\',logdata:\'a=%{tx.a};b=%{tx.b};c=%{tx.c}\'"\nSecAction "id:981103,phase:2,pass,log,msg:\'date-phase2\',logdata:\'a=%{tx.a};b=%{tx.b};c=%{tx.c}\'"\n'
plain='SecRule REQUEST_HEADERS:X-Child "@streq QUINCE" "t:none,setvar:tx.b=quince"\n'
transform='SecRule REQUEST_HEADERS:X-Child "@streq quince" "t:none,t:lowercase,setvar:tx.b=quince"\n'
for name,body in {
'interrupted-effects':starter+action+readback,
'comments':starter+'\n# fruit-only gap\n\n'+action+readback,
'bare-eof':starter,
'comments-eof':starter+'\n# fruit EOF\n\n',
'plain-completed':starter+plain+action+readback,
'transform-completed':starter+transform+action+readback,
'plain-open-action':starter+plain.rstrip().replace('quince"','quince,chain"')+'\n'+action+readback,
'transform-open-action':starter+transform.rstrip().replace('quince"','quince,chain"')+'\n'+action+readback,
'ordinary-terminal':starter+plain+readback,
'literal-method':starter.replace('REQUEST_HEADERS:X-Fruit1','REQUEST_METHOD').replace('@streq pear','@streq PATCH')+action+readback,
'literal-argument':starter.replace('REQUEST_HEADERS:X-Fruit1','ARGS:fruit')+action+readback,
'nonchain':starter.replace(',chain"','"')+action+readback,
'malformed-child':'SecRule REQUEST_HEADERS:X-Fruit1 "@streq pear" "id:981100,phase:1,pass,chain"\nSecRule REQUEST_HEADERS:X-Child "@streq quince" "id:981104,pass"\n'+action,
}.items(): p.joinpath(name+'.conf').write_text(mode+body)
# Preserve the rejected subsequent-independent-ordinary forms above as explicit controls.
read_action='SecAction "id:981105,phase:1,pass,log,msg:\'fig-readback\',logdata:\'a=%{tx.a};b=%{tx.b};c=%{tx.c}\'"\n'
for name,prefix in [('open',starter),('open-comments',starter+'\n# fruit gap\n\n'),('open-plain',starter+plain.rstrip().replace('quince"','quince,chain"')+'\n'),('open-transform',starter+transform.rstrip().replace('quince"','quince,chain"')+'\n'),('open-method',starter.replace('REQUEST_HEADERS:X-Fruit1','REQUEST_METHOD').replace('@streq pear','@streq PATCH')),('open-argument',starter.replace('REQUEST_HEADERS:X-Fruit1','ARGS:fruit'))]:
 p.joinpath(name+'-readback.conf').write_text(mode+prefix+action+read_action)
 p.joinpath(name+'-child-after-action.conf').write_text(mode+prefix+action+plain+read_action+readback)
# Direct readback for bare EOF through a separate call is not an EOF-in-same-parse observation.
p.joinpath('eof-then-action-separate.conf').write_text(mode+starter+read_action)
# No-child pending case retains effects at phase 2 as well, with no later ordinary rule.
p.joinpath('open-phase2-readback.conf').write_text(mode+starter+action+read_action+readback.split('\n')[1]+'\n')
p.joinpath('plain-lowercase-no-transform.conf').write_text(mode+starter+transform.replace(',t:lowercase','')+action+readback)
p.joinpath('open-original-plus-readback.conf').write_text(mode+orig+'SecAction "id:976901,phase:1,pass,log,msg:\'lemon\',logdata:\'a=%{tx.a}\'"\n'+read_action)
