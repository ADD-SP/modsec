#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
int main(){
 modsecurity::ModSecurity e; modsecurity::RulesSet r;
 const char*s="SecRuleEngine On\nSecAction \"id:198401,phase:1,pass,nolog,setvar:TX.fruit_apple=apple,setvar:TX.fruit_pear=pear,setvar:TX.fruit_request=GET\"\nSecRule TX:/^fruit_/ \"@streq %{REQUEST_METHOD}\" \"id:198402,phase:1,pass,log,msg:'fruit-method-hit',setvar:TX.hit=%{MATCHED_VAR_NAME}\"\nSecRule TX:/^fruit_/ \"@streq plum\" \"id:198403,phase:1,pass,log,msg:'fruit-value-hit'\"\n";
 int x=r.load(s); std::cout<<"runtime="<<e.whoAmI()<<" load="<<x<<"\n"; if(x<0){std::cout<<r.getParserError()<<"\n";return 0;}
 for(auto m:{"GET","POST"}) { modsecurity::Transaction t(&e,&r,nullptr); t.processURI("/fruit",m,"HTTP/1.1"); int y=t.processRequestHeaders(); modsecurity::ModSecurityIntervention i{}; int z=t.intervention(&i); std::cout<<"method="<<m<<" headers="<<y<<" intervention="<<z<<" msgs="<<t.m_rulesMessages.size()<<"\n"; for(auto &q:t.m_rulesMessages) std::cout<<"id="<<q.m_rule.m_ruleId<<" msg="<<q.m_message<<" data="<<q.m_data<<"\n"; free(i.url);free(i.log); }
}
