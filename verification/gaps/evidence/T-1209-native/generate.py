from pathlib import Path
p=Path(__file__).parent
lines=['SecRuleEngine On','SecRequestBodyAccess On','SecAuditEngine Off','SecWebAppId fruit-time']
rid=120900
def rule(uri, actions, phase=1):
 global rid
 rid+=1
 lines.append(f'SecRule REQUEST_URI "@streq {uri}" "id:{rid},phase:{phase},pass,nolog,{actions}"')
for ns in ['global','resource']:
 rule('/seed',f'initcol:{ns}=apple')
 rule('/fresh',f'initcol:{ns}=apple')
 rule('/other',f'initcol:{ns}=pear')
 rule('/other-seed',f'initcol:{ns}=pear')
 # distinct-key controls share member names with apple
 for member in ['positive','zero','omitted','baseline','earlier','later','before']:
  rule('/other-seed',f'setvar:{ns}.{member}=pear')
 for member in ['positive','zero','omitted','baseline','earlier','later']:
  rule('/seed',f'setvar:{ns}.{member}=apple')
 rule('/seed',f'setvar:{ns}.earlier=plum')
 rule('/seed',f'expirevar:{ns}.positive=2')
 rule('/seed',f'expirevar:{ns}.zero=0')
 rule('/seed',f'expirevar:{ns}.omitted')
 rule('/seed',f'expirevar:{ns}.earlier=2')
 rule('/seed',f'expirevar:{ns}.later=2')
 rule('/seed',f'setvar:{ns}.later=plum')
 # expiry before any write, secondary observation
 rule('/seed',f'expirevar:{ns}.before=2')
 rule('/seed',f'setvar:{ns}.before=peach')
for phase in [1,2]:
 for ns in ['GLOBAL','RESOURCE']:
  for member in ['positive','zero','omitted','baseline','earlier','later','before']:
   rid+=1
   lines.append(f"""SecRule &{ns}:{member} "@ge 0" "id:{rid},phase:{phase},pass,log,msg:'probe p{phase} {ns}.{member}',logdata:'count=%{{MATCHED_VAR}} value=%{{{ns}.{member}}}'" """.rstrip())
(p/'fruit.conf').write_text('\n'.join(lines)+'\n')
