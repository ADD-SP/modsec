#include <fstream>
#include <iostream>
#include <iterator>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
int main(int argc,char**argv) {
 if(argc!=2) return 2;
 std::ifstream f(argv[1]); if(!f) return 3;
 std::string config((std::istreambuf_iterator<char>(f)),{});
 modsecurity::ModSecurity engine;
 std::cout<<"VERSION "<<engine.whoAmI()<<"\n";
 modsecurity::RulesSet rules;
 int loaded=rules.load(config.c_str(),argv[1]);
 std::cout<<"LOAD "<<loaded<<" ERROR "<<rules.getParserError()<<"\n";
 if(loaded<0) return 0;
 for(const char* method: {"GET","POST","PATCH","GET"}) {
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout<<"TX "<<method<<"\n";
  auto dump=[&](const char*stage,int ret) {
   std::cout<<"STAGE "<<stage<<" RET "<<ret<<"\n";
   for(const auto& m: tx.m_rulesMessages)
    std::cout<<"MESSAGE id="<<m.m_rule.m_ruleId<<" phase="<<m.getPhase()<<" msg=["<<m.m_message<<"] data=["<<m.m_data<<"] match=["<<m.m_match<<"]\n";
  };
  dump("URI",tx.processURI("/fruit",method,"1.1"));
  dump("HEADERS",tx.processRequestHeaders());
  dump("BODY",tx.processRequestBody());
  modsecurity::ModSecurityIntervention it{};
  bool intervention=tx.intervention(&it);
  std::cout<<"INTERVENTION "<<intervention<<" STATUS "<<it.status<<"\n";
  free(it.url);free(it.log);
 }
}
