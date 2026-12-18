#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
int main(int argc,char**argv) {
 if(argc!=2) return 2;
 std::ifstream f(argv[1]); std::stringstream s;s<<f.rdbuf();
 modsecurity::ModSecurity e; modsecurity::RulesSet r;
 std::cout<<e.whoAmI()<<"\n";
 int n=r.load(s.str().c_str()); std::cout<<"load "<<n<<" "<<r.getParserError()<<"\n";
 if(n<0) return 0;
 modsecurity::Transaction t(&e,&r,nullptr);
 std::cout<<"connection "<<t.processConnection("192.0.2.1",1234,"192.0.2.2",80)<<"\n";
 std::cout<<"uri "<<t.processURI("/count","GET","1.1")<<"\n";
 std::cout<<"headers "<<t.processRequestHeaders()<<"\n";
 for(const auto&m:t.m_rulesMessages) std::cout<<m.m_rule.m_ruleId<<" "<<m.m_data<<"\n";
}
