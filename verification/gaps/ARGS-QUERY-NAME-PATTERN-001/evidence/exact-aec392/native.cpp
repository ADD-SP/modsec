#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
int main(int argc,char**argv) {
 if(argc<4)return 2;
 std::ifstream file(argv[1],std::ios::binary); if(!file)return 3;
 std::ostringstream stream;stream<<file.rdbuf(); auto bytes=stream.str();
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 std::cout<<"VERSION "<<engine.whoAmI()<<"\n";
 int loaded=rules.load(bytes.c_str(),argv[1]);
 std::cout<<"LOAD "<<loaded<<" bytes="<<bytes.size()<<" error="<<rules.getParserError()<<"\n";
 if(loaded<0)return 4;
 for(int j=3;j<argc;j++) {
  int i=j-3; modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout<<"RETURN "<<i<<" connection "<<tx.processConnection("127.0.0.1",15321,"127.0.0.1",8080)<<"\n";
  std::cout<<"RETURN "<<i<<" uri "<<tx.processURI(argv[2],argv[j],"1.1")<<"\n";
  size_t count=0;
  for(auto stage:{"headers","body"}) {
   int result=std::string(stage)=="headers"?tx.processRequestHeaders():tx.processRequestBody();
   std::cout<<"RETURN "<<i<<" "<<stage<<" "<<result<<"\n";
   size_t n=0;
   for(auto &m:tx.m_rulesMessages) {
    if(n++<count)continue;
    std::cout<<"RAW "<<i<<" "<<stage<<" "<<m.log()<<"\n";
    std::cout<<"OBS "<<i<<" "<<stage<<" "<<m.m_rule.m_ruleId<<" "<<m.m_message<<" "<<m.m_data<<"\n";
   }
   count=tx.m_rulesMessages.size();
  }
 }
}
