from pathlib import Path
p=Path('/tmp/t1673/evidence')
p.joinpath('cases.tsv').write_text('apple\t200\t485454502f312e31\t0\npear\t201\t485454502f32\t204\nplum-empty\t202\t-\t0\npeach-raw\t203\t70656172ff\t0\n')
rules='SecRuleEngine On\nSecResponseBodyAccess On\n'
for phase in [3,4]:
 for i,var in enumerate(['RESPONSE_STATUS','RESPONSE_PROTOCOL']):
  rules+=f'SecRule {var} "@rx ^" "id:{73000+phase*10+i},phase:{phase},pass,log,msg:\'apple\',logdata:\'%{{MATCHED_VAR}}\',setvar:\'tx.p{phase}{i}=%{{{var}}}\'"\n'
p.joinpath('rules.conf').write_text(rules)
