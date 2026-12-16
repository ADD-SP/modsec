#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
int main(int argc, char **argv) {
 if(argc!=2)return 2;
 std::ifstream input(argv[1]); std::string line,name,conf;
 std::vector<std::pair<std::string,std::string>> cases;
 while(std::getline(input,line)) {
  if(line.rfind("=== ",0)==0) {
   if(!name.empty()) cases.emplace_back(name,conf);
   name=line.substr(4);conf.clear();
  } else conf+=line+"\n";
 }
 if(!name.empty())cases.emplace_back(name,conf);
 modsecurity::ModSecurity ms;
 std::cout<<"VERSION "<<ms.whoAmI()<<"\n";
 for(auto &c:cases) {
  modsecurity::RulesSet rules;
  int loaded=rules.load(c.second.c_str());
  std::cout<<"CASE "<<c.first<<" LOAD "<<loaded<<"\n";
  if(loaded<0){std::cout<<"ERROR "<<rules.getParserError()<<"\n";continue;}
  int seq=0;
  for(auto method:{"GET","POST","GET"}) {
   modsecurity::Transaction tx(&ms,&rules,nullptr);
   int con=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
   int uri=tx.processURI("/fruit",method,"1.1");
   int h=tx.processRequestHeaders(); int l=tx.processLogging();
   std::cout<<"TX "<<seq++<<" "<<method<<" connection="<<con<<" uri="<<uri<<" headers="<<h<<" logging="<<l<<" count="<<tx.m_rulesMessages.size()<<"\n";
   for(auto &m:tx.m_rulesMessages) {
    std::cout<<"MSG id="<<m.m_rule.m_ruleId<<" message=["<<m.m_message<<"] data=["<<m.m_data<<"] tags=";
    for(auto &t:m.m_tags)std::cout<<"["<<t<<"]";
    std::cout<<"\n";
   }
  }
 }
}
