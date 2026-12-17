#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <sstream>
int main(int argc,char**argv) {
 if(argc!=2) return 2;
 if(std::string(argv[1])=="--version") {modsecurity::ModSecurity e; std::cout<<e.whoAmI()<<"\n"; return 0;}
 std::ifstream f(argv[1]); std::stringstream s; s<<f.rdbuf();
 modsecurity::ModSecurity engine; engine.setServerLogCb([](void*, const void*){}); modsecurity::RulesSet rules;
 int loaded=rules.load(s.str().c_str());
 std::cout<<"load|"<<(loaded<0?"error":"ok")<<"\n";
 if(loaded<0) {std::cout<<"diagnostic|"<<rules.getParserError()<<"\n";return 0;}
 for(auto method:{"PATCH","GET","PATCH"}) {
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  int uri=tx.processURI("/quince",method,"1.1");
  int h=tx.processRequestHeaders(); int b=tx.processRequestBody();
  std::cout<<"tx|"<<method<<"|uri="<<uri<<"|headers="<<h<<"|body="<<b<<"\n";
  unsigned i=0;
  for(auto &m:tx.m_rulesMessages) {
   std::cout<<"message|"<<i++<<"|"<<m.m_rule.m_ruleId<<"|"<<m.getPhase()<<"|"<<m.m_severity<<"|"<<m.m_message<<"|"<<m.m_data<<"\n";
  }
 }
}
