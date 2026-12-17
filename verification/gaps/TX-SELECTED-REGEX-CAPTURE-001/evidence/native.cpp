#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
int main(int argc,char**argv) {
 if(argc<3)return 2;
 std::ifstream f(argv[1],std::ios::binary); if(!f)return 3;
 std::ostringstream b;b<<f.rdbuf();auto s=b.str();
 modsecurity::ModSecurity e;modsecurity::RulesSet r;
 std::cout<<"VERSION "<<e.whoAmI()<<"\n";
 int loaded=r.load(s.c_str(),argv[1]);
 std::cout<<"LOAD "<<loaded<<" bytes="<<s.size()<<" error="<<r.getParserError()<<"\n";
 if(loaded<0)return 4;
 for(int j=2;j<argc;++j) {
 int i=j-2; modsecurity::Transaction t(&e,&r,nullptr);
 std::cout<<"RETURN "<<i<<" connection "<<t.processConnection("127.0.0.1",15321,"127.0.0.1",8080)<<"\n";
 std::cout<<"RETURN "<<i<<" uri "<<t.processURI("/local-fruit",argv[j],"1.1")<<"\n";
 std::cout<<"RETURN "<<i<<" headers "<<t.processRequestHeaders()<<"\n";
 size_t count=0;
 for(auto stage:{"headers","body"}) {
 if(std::string(stage)=="body")std::cout<<"RETURN "<<i<<" body "<<t.processRequestBody()<<"\n";
 size_t n=0;
 for(auto &m:t.m_rulesMessages) {
 if(n++<count)continue;
 std::cout<<"RAW "<<i<<" "<<stage<<" "<<m.log()<<"\n";
 std::cout<<"OBS "<<i<<" "<<stage<<" "<<m.m_rule.m_ruleId<<" "<<m.m_message<<" "<<m.m_data<<"\n";
 }
 count=t.m_rulesMessages.size();
 }
 }
}
