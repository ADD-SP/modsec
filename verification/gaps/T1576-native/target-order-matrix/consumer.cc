#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <iomanip>
#include <string>
#include <vector>
int main(int argc, char** argv) {
 if(argc != 2) return 2;
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);
 std::cout << "runtime=" << engine.whoAmI() << " config=" << argv[1] << " load=" << loaded << '\n';
 if(loaded<0) {std::cerr<<rules.getParserError(); return 1;}
 for(bool reverse : {false,true}) for(std::string mode : {"both","only-kiwi","only-papaya","miss","absent","both"}) {
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  auto connection=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
  auto uri=tx.processURI("/fruit","GET","1.1");
  std::vector<std::string> names={"X-Kiwi","X-Papaya","X-Mango"};
  std::vector<std::string> values={"kiwi","papaya","mango"};
  bool triple=std::string(argv[1]).find("triple")!=std::string::npos;
  if(mode!="absent") for(int j=0;j<(triple?3:2);++j) {
   int i=reverse ? (triple?2:1)-j:j;
   std::string value=triple?values[i]:"apple";
   if(mode=="miss" || (mode=="only-kiwi" && i!=0) || (mode=="only-papaya" && i!=1)) value="pear";
   tx.addRequestHeader(names[i],value);
  }
  auto phase=tx.processRequestHeaders();
  std::cout << "reverse="<<reverse<<" mode="<<mode<<" connection="<<connection<<" uri="<<uri<<" phase="<<phase<<"\n";
  for(auto& m:tx.m_rulesMessages) std::cout<<m.m_rule.m_ruleId<<" msg="<<std::quoted(m.m_message)<<" data="<<std::quoted(m.m_data)<<'\n';
 }
}
