#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
int main(int argc,char**argv){
 if(argc!=3)return 2;
 std::ifstream cfg(argv[1],std::ios::binary),inputs(argv[2]);
 if(!cfg||!inputs)return 3;
 std::ostringstream b;b<<cfg.rdbuf();std::string bytes=b.str();
 modsecurity::ModSecurity engine;modsecurity::RulesSet rules;
 std::cout<<"VERSION "<<engine.whoAmI()<<"\n";
 int r=rules.load(bytes.c_str(),argv[1]);
 std::cout<<"LOAD "<<r<<" bytes="<<bytes.size()<<" errors="<<rules.getParserError()<<"\n";
 if(r<0)return 4;
 size_t i=0;std::string uri;
 while(std::getline(inputs,uri)){
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout<<"INPUT "<<i<<" GET "<<uri<<"\n";
  std::cout<<"RETURN "<<i<<" connection "<<tx.processConnection("127.0.0.1",15555,"127.0.0.1",8080)<<"\n";
  std::cout<<"RETURN "<<i<<" uri "<<tx.processURI(uri.c_str(),"GET","1.1")<<"\n";
  tx.addRequestHeader("Host","fruit.invalid");
  size_t seen=0;
  for(std::string phase:{"headers","body"}){
   int result=phase=="headers"?tx.processRequestHeaders():tx.processRequestBody();
   std::cout<<"RETURN "<<i<<" "<<phase<<" "<<result<<"\n";
   size_t n=0;
   for(const auto &m:tx.m_rulesMessages){
    if(n++<seen)continue;
    std::cout<<"RAW "<<i<<" "<<phase<<" "<<m.log()<<"\n";
    std::cout<<"OBS\t"<<i<<"\t"<<phase<<"\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\n";
   }
   seen=tx.m_rulesMessages.size();
  }
  ++i;
 }
}
