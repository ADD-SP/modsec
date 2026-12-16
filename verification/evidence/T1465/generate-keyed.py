from pathlib import Path
p=Path(__file__).resolve().parent
families=['REQUEST_HEADERS_NAMES','REQUEST_HEADERS','RESPONSE_HEADERS_NAMES','RESPONSE_HEADERS']
rules=['SecRuleEngine On']
def rule(target, n, phase, actions):
 rules.append(f'SecRule {target} "@rx ^.*$" "id:{n},phase:{phase},pass,log,'+actions+'"')
for i,f in enumerate(families):
 phase=1 if i<2 else 3
 stem=f'fruit{i}'; n=4000+i*10; key=f'{f}:x-fruit-stand'
 rule(key,n,phase,f"msg:'candidate=%{{MATCHED_VAR}};scalar=%{{{key}}}',logdata:'name=%{{MATCHED_VAR_NAME}}',setvar:TX.{stem}name=%{{MATCHED_VAR_NAME}},setvar:TX.{stem}value=%{{MATCHED_VAR}}")
 rule(f'TX:{stem}name',n+1,phase,f"msg:'later-name=%{{MATCHED_VAR}}',logdata:'stored=%{{TX.{stem}name}}'")
 rule(f'TX:{stem}value',n+2,phase,f"msg:'later-value=%{{MATCHED_VAR}}',logdata:'stored=%{{TX.{stem}value}}'")
 rules.append(f'SecAction "id:{n+3},phase:{phase},pass,log,'+f"msg:'scalar=%{{{key}}}',logdata:'scalar=%{{{key}}}'"+'"')
 if phase==1:
  rule(f'TX:{stem}name',n+4,3,f"msg:'phase3-name=%{{MATCHED_VAR}}',logdata:'stored=%{{TX.{stem}name}}'")
(p/'keyed.conf').write_text('\n'.join(rules)+'\n')
