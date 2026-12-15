#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <memory>
int main(){modsecurity::ModSecurity ms; ms.setConnectorInformation("probe 1"); modsecurity::RulesSet rules; const char *src=R"(SecRuleEngine On
SecRule ARGS:color "@streq green" "id:9901,phase:1,deny,status:461,chain"
SecRule MATCHED_VAR_NAME "@streq ARGS:color" "t:none"
SecRule ARGS:color "@streq blue" "id:9902,phase:1,pass,nolog"
SecRule MATCHED_VAR_NAME "@streq ARGS:color" "id:9903,phase:1,deny,status:462"
)"; int n=rules.load(src); std::cout<<"load="<<n<<" err="<<rules.getParserError()<<"\n"; for(auto uri:{"/?color=green","/?color=blue","/?color=pear"}){modsecurity::Transaction tx(&ms,&rules,nullptr); tx.processURI(uri,"GET","HTTP/1.1"); tx.processRequestHeaders(); modsecurity::ModSecurityIntervention it; bool has=tx.intervention(&it); std::cout<<uri<<" intervention="<<has<<" status="<<it.status<<" url="<<(it.url?it.url:"-")<<"\n";}}
