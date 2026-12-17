from pathlib import Path
p=Path(__file__).resolve().parent
cases=[('single',[('mint','green')]),('several',[('mint','green'),('rose','pink')]),('empty',[('mint','')]),('repeated',[('mint','green'),('mint','fresh'),('rose','pink')])]
rules='SecRuleEngine On\nSecRequestBodyAccess On\n'
i=254300
for phase in [1,2,3]:
 for var in ['ARGS_POST','ARGS','ARGS_POST_NAMES','ARGS_NAMES','MULTIPART_NAME','ARGS_POST:mint','ARGS_POST_NAMES:mint','MULTIPART_NAME:mint']:
  i+=1
  rules+=f'SecRule &{var} "@ge 0" "id:{i},phase:{phase},pass,log,msg:\'p{phase} {var} count=%{{MATCHED_VAR}} first=%{{{var}}}\'"\n'
 for var,val in [('ARGS_POST:mint','green'),('ARGS_POST:mint','fresh'),('ARGS_POST:rose','pink'),('ARGS_POST_NAMES:mint','mint'),('MULTIPART_NAME:mint','mint')]:
  i+=1
  rules+=f'SecRule {var} "@streq {val}" "id:{i},phase:{phase},pass,log,msg:\'p{phase} {var} matches [{val}]\'"\n'
bodies=[]
for name,fields in cases:
 body=''.join('--garden\r\nContent-Disposition: form-data; name="'+k+'"\r\nContent-Type: text/plain\r\n\r\n'+v+'\r\n' for k,v in fields)+'--garden--\r\n'
 bodies.append((name,body))
import json
(p/'rules.conf').write_text(rules)
(p/'cases.json').write_text(json.dumps(bodies,indent=2))
cpp='#include <string>\nconst std::string rules=R"RULES('+rules+')RULES";\nconst std::pair<std::string,std::string> cases[]={\n'+',\n'.join('{'+json.dumps(n)+','+json.dumps(b)+'}' for n,b in bodies)+'};\n'
(p/'fixtures.h').write_text(cpp)
rs='const RULES: &str = r###"'+rules+'"###;\nconst CASES: &[(&str, &str)] = &[\n'+',\n'.join('('+json.dumps(n)+','+json.dumps(b)+')' for n,b in bodies)+'];\n'
(p/'fixtures.rs').write_text(rs)
